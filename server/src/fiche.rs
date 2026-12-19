//! G99 : les composants libres d'un objet, cote serveur (Minecraft 26.3) :
//! - les fonctions d'objet qui les donnent (SetLoreFunction, SetCustomDataFunction, CopyCustomDataFunction,
//!   SetAttributesFunction, ToggleTooltips, SetCustomModelDataFunction, SetContainerLootTable), avec les operations
//!   de liste (ListOperation : replace_all, replace_section, insert, append) ;
//! - les modificateurs d'attributs de ce que porte un joueur (ItemAttributeModifiers) : ils s'ajoutent a ses
//!   attributs tant qu'il les porte a la bonne place, et remplacent ceux de l'objet (degats et cadence d'une arme,
//!   armure d'une piece) ;
//! - le butin d'un conteneur pose (container_loot, SeededContainerLoot) : le coffre se remplit de sa table.
use super::*;
use crate::ordres::Ent;
use shared::commands as cmd;
use serde_json::{json, Value};
use shared::aventure::{self as av, ItemAttr, Rights};

/// Les fonctions d'objet de G99.
pub const FUNCTIONS: [&str; 9] = ["set_lore", "set_custom_data", "copy_custom_data", "set_attributes", "toggle_tooltips", "set_custom_model_data", "set_loot_table", "copy_state", "copy_components"];

/// Les composants de G99, par leurs noms de Minecraft.
pub const COMPONENTS: [&str; 6] = ["lore", "custom_data", "attribute_modifiers", "tooltip_display", "custom_model_data", "container_loot"];

/// Une operation de liste (ListOperation) appliquee a `old` ; trop longue, c'est une erreur.
pub fn list_op<T: Clone>(old: &[T], new: Vec<T>, op: &Value, max: usize) -> Result<Vec<T>, String> {
    let mode = op.get("mode").and_then(|x| x.as_str()).map(shared::selecteur::bare).ok_or("Opération de liste sans « mode »")?;
    let offset = op.get("offset").and_then(|x| x.as_i64()).unwrap_or(0).max(0) as usize;
    let out = match mode {
        "replace_all" => new,
        "replace_section" => {
            if offset > old.len() {
                return Err(format!("Rang hors de la liste : {offset}"));
            }
            let size = op.get("size").and_then(|x| x.as_i64()).map_or(new.len(), |s| s.max(0) as usize);
            let mut out = old[..offset].to_vec();
            out.extend(new);
            out.extend(old.iter().skip(offset + size).cloned());
            out
        }
        "insert" => {
            if offset > old.len() {
                return Err(format!("Rang hors de la liste : {offset}"));
            }
            let mut out = old[..offset].to_vec();
            out.extend(new);
            out.extend(old[offset..].iter().cloned());
            out
        }
        "append" => old.iter().cloned().chain(new).collect(),
        other => return Err(format!("Opération de liste inconnue : {other} (replace_all, replace_section, insert, append)")),
    };
    if out.len() > max {
        return Err(format!("Liste trop longue : {} (au plus {max})", out.len()));
    }
    Ok(out)
}

impl Client {
    /// L'arme tenue ; quand l'objet porte ses propres modificateurs, ses degats et sa cadence sont ceux du poing (les
    /// siens passent par les attributs du joueur).
    pub(crate) fn weapon(&self) -> items::Weapon {
        let w = items::weapon(self.held());
        if self.gear_custom[4] {
            let fist = items::weapon(None);
            items::Weapon { dmg: fist.dmg, speed: fist.speed, ..w }
        } else {
            w
        }
    }

    /// L'armure qui protege d'elle-meme : sans les pieces aux modificateurs propres.
    pub(crate) fn plain_armor(&self) -> [items::Slot; 4] {
        let mut a = self.armor;
        for (k, s) in a.iter_mut().enumerate() {
            if self.gear_custom[k] {
                *s = None;
            }
        }
        a
    }

    /// Ses attributs a garder : sans les modificateurs de ce qu'il porte.
    pub(crate) fn kept_attrs(&self) -> shared::zokusei::Attrs {
        let mut a = self.attrs.clone();
        for (attr, id) in &self.gear {
            a.remove(*attr, id);
        }
        a
    }
}

impl Server {
    /// Les modificateurs de ce que porte chaque joueur (tete, torse, jambes, pieds, main, main gauche) suivent ce
    /// qu'il porte (LivingEntity.collectEquipmentChanges).
    pub(crate) fn gear_tick(&mut self) {
        let ids: Vec<u32> = self.clients.keys().copied().collect();
        for id in ids {
            let Some(c) = self.clients.get(&id) else { continue };
            let worn: [items::Slot; 6] = [c.armor[0], c.armor[1], c.armor[2], c.armor[3], c.inv[c.sel], c.offhand];
            let keys = worn.map(|s| s.map_or(0, |s| s.rights));
            if keys == c.gear_keys {
                continue;
            }
            let mut fresh = Vec::new();
            let mut custom = [false; 6];
            for (k, s) in worn.iter().enumerate() {
                let Some(r) = s.as_ref().and_then(|st| self.rights_of(st)) else { continue };
                custom[k] = !r.attributes.is_empty();
                for a in r.attributes.iter().filter(|a| av::slot_matches(a.slot, k as u8)) {
                    fresh.push((a.attr, shared::zokusei::Modifier { id: a.id.clone(), amount: a.amount, op: a.op }));
                }
            }
            let Some(c) = self.clients.get_mut(&id) else { continue };
            let changed = !c.gear.is_empty() || !fresh.is_empty();
            for (a, mid) in std::mem::take(&mut c.gear) {
                c.attrs.remove(a, &mid);
            }
            for (a, m) in fresh {
                c.gear.push((a, m.id.clone()));
                c.attrs.put(a, m);
            }
            c.gear_keys = keys;
            c.gear_custom = custom;
            if changed {
                self.attrs_changed(Ent::Player(id));
            }
        }
    }

    /// Un conteneur pose d'un objet qui porte sa table de butin se remplit de celle-ci (une graine nulle : au hasard).
    pub(crate) fn container_loot_placed(&mut self, cell: [i32; 3], b: blocks::B, st: &Stack) {
        let Some(r) = self.rights_of(st) else { return };
        let Some((table, seed)) = r.loot.rsplit_once('@') else { return };
        let fills = blocks::is_chest(b) || shared::jubako::is(b) || matches!(b, blocks::TARU | blocks::DROPPER | blocks::DISPENSER | blocks::HOPPER);
        if !fills {
            return;
        }
        let seed: i64 = seed.parse().unwrap_or(0);
        let mut loot = match loot_table(table) {
            Some(Table::Vault) => shared::shiren::vault_loot(&mut self.rng, false).into_iter().map(Some).collect(),
            Some(Table::Chest(dim, t)) => {
                let world = self.world.graine();
                let (s, p) = if seed == 0 { (world, cell) } else { (shared::gen::Seed::new64(seed, world.v), [0, 0, 0]) };
                shared::gen::chest_loot(dim, s, p, t)
            }
            None => return,
        };
        loot.resize(blocks::container_slots(b), None);
        self.world.chests.insert(cell, loot);
        self.cont_dirty.insert(cell);
    }

    /// Un composant de G99 donne (ou retire, `!nom`) par `set_components` ; `None` : ce n'en est pas un.
    pub(crate) fn rights_component(&mut self, st: Stack, key: &str, v: &Value) -> Option<Result<Stack, String>> {
        let remove = key.starts_with('!');
        let name = av::component_name(key.trim_start_matches('!'));
        if !COMPONENTS.contains(&name.as_str()) {
            return None;
        }
        let mut r = self.rights_of(&st).unwrap_or_default();
        if remove {
            clear(&mut r, &name);
        } else if let Err(e) = av::set_component(&mut r, &name, v) {
            return Some(Err(e));
        }
        Some(Ok(self.with_rights(st, &r)))
    }

    /// Une fonction d'objet de G99 ; `None` : ce n'en est pas une.
    pub(crate) fn rights_function(&mut self, who: u32, st: Stack, name: &str, f: &Value) -> Option<Result<Stack, String>> {
        if !FUNCTIONS.contains(&name) {
            return None;
        }
        Some(self.rights_function_do(who, st, name, f))
    }

    fn rights_function_do(&mut self, who: u32, st: Stack, name: &str, f: &Value) -> Result<Stack, String> {
        let need = |k: &str| f.get(k).ok_or_else(|| format!("{name} sans « {k} »"));
        let mut r = self.rights_of(&st).unwrap_or_default();
        match name {
            "set_lore" => {
                let Value::Array(list) = need("lore")? else { return Err("set_lore : « lore » doit être une liste".into()) };
                let lines: Vec<String> = list.iter().map(|v| self.line_of(who, v)).collect();
                r.lore = list_op(&r.lore, lines, f, 256)?;
            }
            "set_custom_data" => {
                let tag = match need("tag")? {
                    Value::String(s) => shared::snbt::parse(s)?,
                    v => v.clone(),
                };
                if !tag.is_object() {
                    return Err("set_custom_data : un composé est attendu".into());
                }
                let mut data = serde_json::from_str::<Value>(&r.custom_data).unwrap_or_else(|_| json!({}));
                shared::snbt::merge(&mut data, &tag);
                av::set_component(&mut r, "custom_data", &data)?;
            }
            "copy_custom_data" => {
                let source = match need("source")? {
                    Value::String(s) => match shared::selecteur::bare(s) {
                        "this" => self.clients.contains_key(&who).then(|| self.ent_data(Ent::Player(who))),
                        "block_entity" => return Err("copy_custom_data : /objet ne fournit pas de bloc".into()),
                        _ => None,
                    },
                    Value::Object(m) => match m.get("type").and_then(|x| x.as_str()).map(shared::selecteur::bare) {
                        Some("storage") => {
                            let k = m.get("source").and_then(|x| x.as_str()).ok_or("copy_custom_data : stockage sans « source »")?;
                            Some(self.data_read(&donnees::Target::Storage(k.to_string()))?)
                        }
                        Some("context") => match m.get("target").and_then(|x| x.as_str()).map(shared::selecteur::bare) {
                            Some("this") => self.clients.contains_key(&who).then(|| self.ent_data(Ent::Player(who))),
                            Some("block_entity") => return Err("copy_custom_data : /objet ne fournit pas de bloc".into()),
                            _ => None,
                        },
                        other => return Err(format!("copy_custom_data : source inconnue : {}", other.unwrap_or("?"))),
                    },
                    _ => return Err("copy_custom_data : source invalide".into()),
                };
                // Sans source (pas d'entite « this »), l'objet ne change pas (comme Minecraft).
                let Some(source) = source else { return Ok(st) };
                let Value::Array(ops) = need("ops")? else { return Err("copy_custom_data : « ops » doit être une liste".into()) };
                let mut data = serde_json::from_str::<Value>(&r.custom_data).unwrap_or_else(|_| json!({}));
                for op in ops {
                    let from = shared::snbt::path(op.get("source").and_then(|x| x.as_str()).ok_or("Copie sans « source »")?)?;
                    let to = shared::snbt::path(op.get("target").and_then(|x| x.as_str()).ok_or("Copie sans « target »")?)?;
                    let Some(v) = shared::snbt::get(&source, &from).cloned() else { continue };
                    match op.get("op").and_then(|x| x.as_str()).unwrap_or("replace") {
                        "replace" => shared::snbt::set(&mut data, &to, v)?,
                        "append" => {
                            let mut list = shared::snbt::get(&data, &to).and_then(|x| x.as_array()).cloned().unwrap_or_default();
                            match v {
                                Value::Array(a) => list.extend(a),
                                v => list.push(v),
                            }
                            shared::snbt::set(&mut data, &to, Value::Array(list))?;
                        }
                        "merge" => {
                            let mut into = shared::snbt::get(&data, &to).filter(|x| x.is_object()).cloned().unwrap_or_else(|| json!({}));
                            shared::snbt::merge(&mut into, &v);
                            shared::snbt::set(&mut data, &to, into)?;
                        }
                        other => return Err(format!("Copie inconnue : {other} (replace, append, merge)")),
                    }
                }
                av::set_component(&mut r, "custom_data", &data)?;
            }
            "set_attributes" => {
                let Value::Array(mods) = need("modifiers")? else { return Err("set_attributes : « modifiers » doit être une liste".into()) };
                let replace = f.get("replace").and_then(|x| x.as_bool()).unwrap_or(true);
                let mut list = if replace {
                    Vec::new()
                } else if r.attributes.is_empty() {
                    av::default_attrs(st.id)
                } else {
                    r.attributes.clone()
                };
                for m in mods {
                    let word = m.get("attribute").or_else(|| m.get("type")).and_then(|x| x.as_str()).ok_or("Modificateur sans « attribute »")?;
                    let attr = shared::zokusei::find(word).ok_or_else(|| format!("Attribut inconnu : {word}"))?;
                    let id = shared::zokusei::modifier_id(m.get("id").and_then(|x| x.as_str()).ok_or("Modificateur sans « id »")?);
                    let amount = self.loot_num(m.get("amount").ok_or("Modificateur sans « amount »")?, false)?;
                    let op = av::op_of(m.get("operation").and_then(|x| x.as_str()).ok_or("Modificateur sans « operation »")?)?;
                    let slots: Vec<u8> = match m.get("slot").ok_or("Modificateur sans « slot »")? {
                        Value::String(s) => vec![av::slot_group(s).ok_or_else(|| format!("Emplacement inconnu : {s}"))?],
                        Value::Array(a) => a.iter().map(|s| { let s = s.as_str().unwrap_or_default(); av::slot_group(s).ok_or_else(|| format!("Emplacement inconnu : {s}")) }).collect::<Result<_, _>>()?,
                        _ => return Err("Emplacement invalide".into()),
                    };
                    if slots.is_empty() {
                        return Err("Modificateur sans emplacement".into());
                    }
                    let slot = slots[self.rng.range(0, slots.len() as i32) as usize];
                    list.retain(|a| !(a.attr == attr && a.id == id));
                    list.push(ItemAttr { attr, id, amount, op, slot });
                }
                r.attributes = list;
            }
            "toggle_tooltips" => {
                let Value::Object(m) = need("toggles")? else { return Err("toggle_tooltips : « toggles » doit être un objet".into()) };
                for (k, show) in m {
                    let k = av::component_name(k);
                    r.hidden.retain(|h| *h != k);
                    if !show.as_bool().unwrap_or(true) {
                        r.hidden.push(k);
                    }
                }
            }
            "set_custom_model_data" => {
                let mut data = serde_json::from_str::<Value>(&r.model_data).unwrap_or_else(|_| json!({}));
                for k in ["floats", "flags", "strings", "colors"] {
                    let Some(op) = f.get(k) else { continue };
                    let Value::Array(raw) = op.get("values").ok_or_else(|| format!("{k} sans « values »"))? else { return Err(format!("{k} : « values » doit être une liste")) };
                    let mut new = Vec::new();
                    for v in raw {
                        new.push(match k {
                            "floats" => json!(self.loot_num(v, false)?),
                            "colors" => json!(self.loot_num(v, true)? as i64),
                            "flags" => json!(v.as_bool().ok_or("Drapeau invalide")?),
                            _ => json!(v.as_str().ok_or("Texte invalide")?),
                        });
                    }
                    let old = data.get(k).and_then(|x| x.as_array()).cloned().unwrap_or_default();
                    data[k] = Value::Array(list_op(&old, new, op, usize::MAX)?);
                }
                av::set_component(&mut r, "custom_model_data", &data)?;
            }
            "set_loot_table" => {
                let table = need("name").or_else(|_| need("loot_table"))?.as_str().ok_or("set_loot_table : nom invalide")?;
                if loot_table(table).is_none() {
                    return Err(format!("Table inconnue : {table}. Choix : {}, coffre_des_epreuves", donnees::TABLES.map(|t| t.0).join(", ")));
                }
                let seed = f.get("seed").and_then(|x| x.as_i64()).unwrap_or(0);
                av::set_component(&mut r, "container_loot", &json!({"loot_table": shared::selecteur::bare(table), "seed": seed}))?;
            }
            // Ni bloc ni etat de bloc dans le contexte de /objet : Minecraft refuse ces fonctions.
            _ => return Err(format!("{name} demande un bloc, que /objet ne fournit pas")),
        }
        Ok(self.with_rights(st, &r))
    }

    /// Une ligne de texte : brute, ou un composant (ses selecteurs et ses scores lus depuis `who`).
    fn line_of(&mut self, who: u32, v: &Value) -> String {
        match v {
            Value::String(s) if !matches!(s.trim().chars().next(), Some('{' | '[' | '"')) => s.clone(),
            Value::String(s) => self.rich(who, s),
            other => self.rich(who, &other.to_string()),
        }
    }
}

/// Une table de butin, par son nom (`/butin table`).
pub enum Table {
    Vault,
    Chest(shared::terre::Terre, u8),
}

pub fn loot_table(name: &str) -> Option<Table> {
    let name = cmd::plain(shared::selecteur::bare(name));
    if matches!(name.as_str(), "coffre_des_epreuves" | "vault") {
        return Some(Table::Vault);
    }
    donnees::TABLES.iter().find(|t| t.0 == name).map(|t| Table::Chest(t.1, t.2))
}

/// Retire un composant de G99.
pub fn clear(r: &mut Rights, name: &str) {
    match name {
        "lore" => r.lore.clear(),
        "custom_data" => r.custom_data.clear(),
        "attribute_modifiers" => r.attributes.clear(),
        "tooltip_display" => {
            r.hide_tooltip = false;
            r.hidden.clear();
        }
        "custom_model_data" => r.model_data.clear(),
        "container_loot" => r.loot.clear(),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn list_operations_like_minecraft() {
        let old = vec![1, 2, 3];
        assert_eq!(list_op(&old, vec![9], &json!({"mode": "replace_all"}), 256).unwrap(), vec![9]);
        assert_eq!(list_op(&old, vec![9], &json!({"mode": "append"}), 256).unwrap(), vec![1, 2, 3, 9]);
        assert_eq!(list_op(&old, vec![9], &json!({"mode": "insert", "offset": 1}), 256).unwrap(), vec![1, 9, 2, 3]);
        assert_eq!(list_op(&old, vec![9], &json!({"mode": "replace_section", "offset": 1}), 256).unwrap(), vec![1, 9, 3]);
        assert_eq!(list_op(&old, vec![9], &json!({"mode": "replace_section", "offset": 1, "size": 2}), 256).unwrap(), vec![1, 9]);
        assert!(list_op(&old, vec![9], &json!({"mode": "insert", "offset": 4}), 256).is_err());
        assert!(list_op(&old, vec![9], &json!({}), 256).is_err());
        assert!(list_op(&old, vec![9], &json!({"mode": "append"}), 3).is_err());
        // Les modificateurs d'une epee et d'un casque.
        let sword = av::default_attrs(sword_id());
        assert!(sword.iter().any(|a| a.attr == shared::zokusei::ATTACK_DAMAGE && a.slot == av::MAINHAND));
        let lines = av::attr_lines(&sword);
        assert_eq!(lines[1], "§7Dans la main principale :");
        assert!(lines.iter().any(|l| l.starts_with("§2 ") && l.ends_with("Dégâts")), "{lines:?}");
        assert!(av::attr_lines(&[ItemAttr { attr: shared::zokusei::MOVEMENT_SPEED, id: "a".into(), amount: 0.5, op: 1, slot: av::FEET }]).contains(&"§9+50 % Vitesse".to_string()));
        assert_eq!(av::attr_label(shared::zokusei::ATTACK_SPEED), "Vitesse d'attaque");
    }

    fn sword_id() -> items::Id {
        (items::TOOL_BASE..items::TOOL_BASE + 20).find(|i| items::tool(*i).map(|t| t.0) == Some(items::SWORD)).unwrap()
    }

    fn player(srv: &mut Server) {
        let (tx, _rx) = std::sync::mpsc::channel();
        let mut c = crate::Client::new(tx, [0.5, 80.0, 0.5]);
        c.ready = true;
        c.name = "Ren".into();
        srv.clients.insert(1, c);
    }

    fn held(srv: &Server) -> Stack {
        let c = &srv.clients[&1];
        c.inv[c.sel].unwrap()
    }

    fn modify(srv: &mut Server, f: &str) -> Result<String, String> {
        srv.cmd_item(1, &["modifier", "entite", "@s", "main", f])
    }

    /// Les fonctions d'objet de G99 sur l'objet en main, et ce qu'elles font : lore, donnees libres (copiees d'un
    /// stockage), info-bulle, donnees de modele, modificateurs portes (qui remplacent les degats de l'epee), butin
    /// d'un coffre pose ; et les composants dans les donnees du joueur.
    #[test]
    fn item_components_like_minecraft() {
        use shared::zokusei as zk;
        let mut srv = Server::new(62, None);
        player(&mut srv);
        let sword = sword_id();
        {
            let c = srv.clients.get_mut(&1).unwrap();
            let k = c.sel;
            c.inv[k] = Some(Stack::new(sword, 1));
        }
        let rights = |srv: &Server| srv.rights_of(&held(srv)).unwrap_or_default();
        // Le lore : il faut un mode ; ajout, insertion, remplacement d'une partie.
        assert!(modify(&mut srv, r#"{function:"set_lore",lore:["a"]}"#).is_err());
        modify(&mut srv, r#"{function:"set_lore",lore:["a","b"],mode:"replace_all"}"#).unwrap();
        modify(&mut srv, r#"{function:"set_lore",lore:['{"text":"c"}'],mode:"insert",offset:1}"#).unwrap();
        assert_eq!(rights(&srv).lore, vec!["a", "c", "b"]);
        modify(&mut srv, r#"{function:"set_lore",lore:["z"],mode:"replace_section",offset:2}"#).unwrap();
        assert_eq!(rights(&srv).lore, vec!["a", "c", "z"]);
        // Les donnees libres se fusionnent ; copiees d'un stockage.
        modify(&mut srv, r#"{function:"set_custom_data",tag:"{a:1,b:{c:2}}"}"#).unwrap();
        modify(&mut srv, r#"{function:"set_custom_data",tag:{b:{d:3}}}"#).unwrap();
        assert_eq!(serde_json::from_str::<Value>(&rights(&srv).custom_data).unwrap(), json!({"a": 1, "b": {"c": 2, "d": 3}}));
        srv.ordres.storage.insert("epicube:t".into(), json!({"x": {"y": 7}, "l": [1, 2]}));
        modify(&mut srv, r#"{function:"copy_custom_data",source:{type:"storage",source:"epicube:t"},ops:[{source:"x.y",target:"a",op:"replace"},{source:"l",target:"m",op:"append"}]}"#).unwrap();
        let data = serde_json::from_str::<Value>(&rights(&srv).custom_data).unwrap();
        assert_eq!((data["a"].clone(), data["m"].clone()), (json!(7), json!([1, 2])));
        assert!(modify(&mut srv, r#"{function:"copy_custom_data",source:"block_entity",ops:[]}"#).is_err());
        // L'info-bulle : un composant cache, puis montre.
        modify(&mut srv, r#"{function:"toggle_tooltips",toggles:{"minecraft:enchantments":false,"lore":false}}"#).unwrap();
        assert!(rights(&srv).hides("enchantments") && rights(&srv).hides("lore"));
        modify(&mut srv, r#"{function:"toggle_tooltips",toggles:{lore:true}}"#).unwrap();
        assert!(!rights(&srv).hides("lore"));
        // Les donnees de modele.
        modify(&mut srv, r#"{function:"set_custom_model_data",floats:{values:[1.5,{type:"constant",value:2}],mode:"replace_all"},strings:{values:["k"],mode:"append"}}"#).unwrap();
        assert_eq!(serde_json::from_str::<Value>(&rights(&srv).model_data).unwrap(), json!({"floats": [1.5, 2.0], "strings": ["k"]}));
        // Les modificateurs : l'epee frappe comme un poing, plus ses +10 de degats en main.
        let before = srv.clients[&1].weapon();
        assert!(before.dmg > 1.0);
        modify(&mut srv, r#"{function:"set_attributes",modifiers:[{id:"epicube:lame",attribute:"attack_damage",operation:"add_value",amount:10,slot:"mainhand"},{id:"epicube:pas",attribute:"generic.movement_speed",operation:"add_multiplied_base",amount:{type:"uniform",min:0.5,max:0.5},slot:["feet"]}]}"#).unwrap();
        assert_eq!(rights(&srv).attributes.len(), 2);
        srv.gear_tick();
        let c = &srv.clients[&1];
        assert_eq!(c.weapon().dmg, 1.0);
        assert_eq!(c.attrs.delta(zk::ATTACK_DAMAGE, 1.0), 10.0);
        assert!(!c.attrs.touches(zk::MOVEMENT_SPEED) || c.attrs.delta(zk::MOVEMENT_SPEED, 0.1) == 0.0, "les pieds ne portent pas l'epee");
        // Sans remplacer, les modificateurs de l'objet restent (le meme id se remplace).
        modify(&mut srv, r#"{function:"set_attributes",replace:false,modifiers:[{id:"epicube:lame",attribute:"attack_damage",operation:"add_value",amount:3,slot:"mainhand"}]}"#).unwrap();
        assert_eq!(rights(&srv).attributes.iter().filter(|a| a.id == "epicube:lame").map(|a| a.amount).collect::<Vec<_>>(), vec![3.0]);
        srv.gear_tick();
        assert_eq!(srv.clients[&1].attrs.delta(zk::ATTACK_DAMAGE, 1.0), 3.0);
        // Gardes : les modificateurs portes ne se gardent pas avec le joueur.
        assert_eq!(srv.clients[&1].kept_attrs().delta(zk::ATTACK_DAMAGE, 1.0), 0.0);
        // L'objet lache, ils s'en vont.
        {
            let c = srv.clients.get_mut(&1).unwrap();
            let k = c.sel;
            c.inv[k] = None;
        }
        srv.gear_tick();
        assert_eq!(srv.clients[&1].attrs.delta(zk::ATTACK_DAMAGE, 1.0), 0.0);
        assert_eq!(srv.clients[&1].weapon(), items::weapon(None));
        // Les composants dans les donnees, et lus de donnees.
        {
            let c = srv.clients.get_mut(&1).unwrap();
            let k = c.sel;
            c.inv[k] = Some(Stack::new(sword, 1));
        }
        modify(&mut srv, r#"{function:"set_components",components:{"minecraft:lore":["L"],"!enchantments":{}}}"#).unwrap();
        let v = srv.ent_data(Ent::Player(1));
        let me = v["Inventory"].as_array().unwrap().iter().find(|x| x.get("components").is_some()).cloned().unwrap();
        assert_eq!(me["components"]["lore"], json!(["L"]));
        modify(&mut srv, r#"{function:"set_components",components:{"!lore":{}}}"#).unwrap();
        assert!(srv.rights_of(&held(&srv)).is_none());
        // Le butin d'un coffre pose : une table connue, une graine qui fixe le tirage.
        assert!(modify(&mut srv, r#"{function:"set_loot_table",name:"nulle_part"}"#).is_err());
        let chest = Stack::new(blocks::CHEST as shared::items::Id, 1);
        {
            let c = srv.clients.get_mut(&1).unwrap();
            let k = c.sel;
            c.inv[k] = Some(chest);
        }
        modify(&mut srv, r#"{function:"set_loot_table",name:"minecraft:mine",seed:42,type:"chest"}"#).unwrap();
        let st = held(&srv);
        assert_eq!(rights(&srv).loot, "mine@42");
        for cell in [[0, 70, 0], [5, 70, 5]] {
            srv.container_loot_placed(cell, blocks::CHEST, &st);
        }
        let (a, b) = (&srv.world.chests[&[0, 70, 0]], &srv.world.chests[&[5, 70, 5]]);
        assert_eq!(a.len(), 27);
        assert!(a.iter().any(|s| s.is_some()));
        assert_eq!(a, b, "la meme graine, le meme butin");
        // Ni bloc ni etat dans le contexte de /objet.
        assert!(modify(&mut srv, r#"{function:"copy_state",block:"chest",properties:[]}"#).is_err());
    }
}
