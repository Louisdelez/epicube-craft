//! G12 : les donnees, les emplacements et le butin des commandes de Minecraft 26.3 :
//! - `/donnees` (DataCommands) : lire, fusionner, modifier et retirer les donnees d'une entite, d'un bloc a
//!   contenu, ou d'un stockage libre ; les joueurs se lisent mais ne se modifient pas (comme Minecraft) ;
//! - `/objet` (ItemCommands) : remplacer ce qu'il y a dans un emplacement (`conteneur.N`, `barre.N`,
//!   `inventaire.N`, `armure.tete`..., `main`, `main_gauche`), avec un objet ou depuis un autre emplacement ;
//!   modifier l'objet d'un emplacement par les fonctions d'objet de Minecraft (G28 : nombres tires au hasard,
//!   suites, filtres, enchantements, remedes, teintures, airs, soupes...) ;
//! - `/butin` (LootCommand) : donner, poser, inserer ou remplacer le butin d'une creature tuee, d'un bloc mine,
//!   d'une peche ou d'une table de coffre.
use super::*;
use crate::ordres::Ent;
use serde_json::{json, Value};
use shared::commands as cmd;
use shared::mobs as mk;
use shared::snbt;

/// Les tables de coffre de `/butin ... table` : nom, monde, numero de table.
pub const TABLES: [(&str, shared::terre::Terre, u8); 29] = [
    ("mine", 0, 0),
    ("maison", 0, 1),
    ("sanctuaire", 0, 2),
    ("tombe", 0, 3),
    ("temple", 0, 4),
    ("ruine", 0, 5),
    ("kamakura", 0, 6),
    ("avant_poste", 0, 7),
    ("camp", 0, 8),
    ("manoir", 0, 9),
    ("jingu_couloir", 0, 10),
    ("jingu_croisement", 0, 11),
    ("jingu_bibliotheque", 0, 12),
    ("cite_obscure", 0, 13),
    ("glaciere", 0, 14),
    ("epreuves_reserve", 0, 15),
    ("epreuves_entree", 0, 16),
    ("epave_carte", 0, 17),
    ("epave_vivres", 0, 18),
    ("epave_tresor", 0, 19),
    ("wako", 0, 20),
    ("minasoko_petit", 0, 21),
    ("minasoko_grand", 0, 22),
    ("forteresse", 1, 6),
    ("onigashima_tresor", 1, 7),
    ("onigashima_autre", 1, 8),
    ("onigashima_pont", 1, 9),
    ("onigashima_ecurie", 1, 10),
    ("cite_celeste", 2, 40),
];

/// Un emplacement : d'un joueur, d'une creature, ou d'un bloc a contenu.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Slot {
    /// Un rang de l'inventaire du joueur (ou du contenu d'un bloc).
    Inv(usize),
    Armor(usize),
    MainHand,
    OffHand,
}

/// Lit un emplacement (SlotArgument).
pub fn slot_from(word: &str) -> Option<Slot> {
    let w = cmd::plain(word);
    let num = |p: &str, n: usize| w.strip_prefix(p).and_then(|r| r.parse::<usize>().ok()).filter(|k| *k < n);
    if let Some(k) = num("conteneur.", 54).or_else(|| num("container.", 54)) {
        return Some(Slot::Inv(k));
    }
    if let Some(k) = num("barre.", 9).or_else(|| num("hotbar.", 9)) {
        return Some(Slot::Inv(k));
    }
    if let Some(k) = num("inventaire.", 27).or_else(|| num("inventory.", 27)) {
        return Some(Slot::Inv(9 + k));
    }
    Some(match w.as_str() {
        "armure.tete" | "armor.head" => Slot::Armor(0),
        "armure.torse" | "armor.chest" => Slot::Armor(1),
        "armure.jambes" | "armor.legs" => Slot::Armor(2),
        "armure.pieds" | "armor.feet" => Slot::Armor(3),
        "main" | "weapon" | "weapon.mainhand" => Slot::MainHand,
        "main_gauche" | "weapon.offhand" => Slot::OffHand,
        _ => return None,
    })
}

/// Un objet en donnees : `{id, count}` (et son usure, ses enchantements ; G99 : ses composants libres).
fn stack_json(st: &Stack, names: &HashMap<u64, String>) -> Value {
    let mut v = json!({"id": cmd::item_word(st.id), "count": st.n});
    if items::max_dur(st.id) > 0 {
        v["damage"] = json!(items::max_dur(st.id).saturating_sub(st.dur));
    }
    let ench: serde_json::Map<String, Value> = (0..shared::ench::COUNT as u8).filter(|e| st.ench.level(*e) > 0).map(|e| (cmd::ench_word(e), json!(st.ench.level(e)))).collect();
    if !ench.is_empty() {
        v["enchantments"] = Value::Object(ench);
    }
    let comps = names.get(&st.rights).and_then(|t| shared::aventure::parse(t).ok()).map(|r| shared::aventure::component_values(&r)).unwrap_or_default();
    if !comps.is_empty() {
        v["components"] = Value::Object(comps);
    }
    v
}

/// Un objet lu de donnees (G99 : ses composants libres se gardent avec les noms).
fn stack_of(v: &Value, names: &mut HashMap<u64, String>) -> Result<Stack, String> {
    let word = v.get("id").and_then(|x| x.as_str()).ok_or("Objet sans « id »")?;
    let id = cmd::item_from(shared::selecteur::bare(word)).ok_or_else(|| format!("Objet inconnu : {word}"))?;
    let n = v.get("count").or_else(|| v.get("Count")).and_then(|x| x.as_i64()).unwrap_or(1).clamp(1, items::max_stack(id) as i64) as u8;
    let mut st = Stack::new(id, n);
    if let Some(d) = v.get("damage").and_then(|x| x.as_i64()) {
        st.dur = items::max_dur(id).saturating_sub(d.max(0) as u16);
    }
    if let Some(Value::Object(m)) = v.get("enchantments") {
        for (k, l) in m {
            if let (Some(e), Some(l)) = (cmd::ench_from(k), l.as_i64()) {
                st.ench = st.ench.with(e, l.clamp(1, 255) as u8);
            }
        }
    }
    if let Some(Value::Object(m)) = v.get("components") {
        let mut r = shared::aventure::Rights::default();
        for (k, c) in m {
            shared::aventure::set_component(&mut r, k, c)?;
        }
        if !r.is_empty() {
            let key = shared::aventure::key(&r);
            names.insert(key, r.text());
            st.rights = key;
        }
    }
    Ok(st)
}

fn list_json(slots: &[items::Slot], names: &HashMap<u64, String>) -> Value {
    Value::Array(slots.iter().enumerate().filter_map(|(k, s)| s.as_ref().map(|st| {
        let mut v = stack_json(st, names);
        v["Slot"] = json!(k);
        v
    })).collect())
}

/// D'ou viennent ou vont des donnees.
#[derive(Clone, Debug)]
pub(crate) enum Target {
    Ent(Ent),
    Block([i32; 3]),
    Storage(String),
}

impl Server {
    /// Les donnees d'une entite (lecture).
    pub(crate) fn ent_data(&self, e: Ent) -> Value {
        let pos = self.ent_pos(e).unwrap_or_default();
        let rot = self.ent_rot(e);
        let tags: Vec<String> = self.ent_tags(e).into_iter().collect();
        let dim = shared::terre::mot(self.ent_dim(e));
        let mut v = json!({"Pos": pos, "Rotation": rot, "Tags": tags, "Dimension": dim});
        if let Some(t) = self.ent_team(e) {
            v["Team"] = json!(t);
        }
        match e {
            Ent::Player(id) => {
                if let Some(c) = self.clients.get(&id) {
                    v["id"] = json!("joueur");
                    v["Name"] = json!(c.name);
                    v["Health"] = json!(c.hp);
                    v["foodLevel"] = json!(c.hunger);
                    v["foodSaturationLevel"] = json!(c.saturation);
                    v["XpLevel"] = json!(shared::ench::level_of(c.xp).0);
                    v["XpTotal"] = json!(c.xp);
                    v["Air"] = json!((c.air * 30.0).round());
                    v["Fire"] = json!(c.fire);
                    v["OnGround"] = json!(c.on_ground);
                    v["SelectedItemSlot"] = json!(c.sel);
                    v["playerGameType"] = json!(c.mode);
                    v["Inventory"] = list_json(&c.inv, &self.names);
                    v["ArmorItems"] = list_json(&c.armor, &self.names);
                    v["OffHandItem"] = c.offhand.as_ref().map_or(json!({}), |st| stack_json(st, &self.names));
                }
            }
            Ent::Mob(id) => {
                if let Some(m) = self.mobs.iter().find(|m| m.id == id) {
                    v["id"] = json!(cmd::mob_word(m.espece()));
                    v["Health"] = json!(m.hp);
                    v["Motion"] = json!(m.vel.to_array());
                    v["Age"] = json!((m.age * 20.0).round());
                    v["Fire"] = json!(m.fire);
                    if let Some(n) = &m.name {
                        v["CustomName"] = json!(n);
                    }
                    v["HandItems"] = list_json(&[m.hand, m.stand.as_ref().and_then(|s| s.off)], &self.names);
                    v["ArmorItems"] = list_json(&[m.wear[2], m.wear[1], m.wear[0], m.head], &self.names);
                    // G23 : l'allure du yoroi-kake.
                    if m.kind == mk::YOROI_KAKE {
                        use shared::yoroikake as yk;
                        let l = m.stand.as_ref().map(|s| s.look).unwrap_or_default();
                        v["ShowArms"] = json!(l.flags & yk::ARMS != 0);
                        v["Small"] = json!(l.flags & yk::SMALL != 0);
                        v["NoBasePlate"] = json!(l.flags & yk::NO_PLATE != 0);
                        v["Invisible"] = json!(l.flags & yk::INVISIBLE != 0);
                        v["DisabledSlots"] = json!(l.disabled);
                        let pose: serde_json::Map<String, Value> = yk::POSE_KEYS.iter().zip(l.pose).map(|(k, p)| (k.to_string(), json!(p))).collect();
                        v["Pose"] = Value::Object(pose);
                    }
                    Self::kazari_read(m, &mut v);
                }
            }
            Ent::Drop(id) => {
                if let Some(d) = self.drops.iter().find(|d| d.id == id) {
                    v["id"] = json!("objet");
                    v["Item"] = stack_json(&d.stack, &self.names);
                    v["Motion"] = json!(d.vel.to_array());
                    v["Age"] = json!((d.age * 20.0).round());
                }
            }
        }
        v
    }

    /// Ecrit des donnees sur une creature ou un objet au sol (les cles que Minecraft laisse changer).
    fn ent_write(&mut self, e: Ent, v: &Value) -> Result<(), String> {
        let num = |k: &str| v.get(k).and_then(|x| x.as_f64());
        let vec3 = |k: &str| -> Option<Vec3> {
            let a = v.get(k)?.as_array()?;
            Some(Vec3::new(a.first()?.as_f64()?, a.get(1)?.as_f64()?, a.get(2)?.as_f64()?))
        };
        match e {
            Ent::Player(_) => Err("On ne change pas les données d'un joueur".into()),
            Ent::Mob(id) => {
                let tags = v.get("Tags").and_then(|t| t.as_array()).map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect::<Vec<_>>());
                let m = self.mobs.iter_mut().find(|m| m.id == id).ok_or("Créature introuvable")?;
                if let Some(h) = num("Health") {
                    m.hp = h.clamp(0.0, 1024.0);
                    m.shaken |= m.hp <= 0.0;
                }
                if let Some(p) = vec3("Pos") {
                    m.pos = p;
                }
                if let Some(mv) = vec3("Motion") {
                    m.vel = mv * 20.0;
                }
                if let Some(r) = v.get("Rotation").and_then(|r| r.get(0)).and_then(|x| x.as_f64()) {
                    m.yaw = crate::ordres::from_mc([r, 0.0]).0;
                }
                if let Some(a) = num("Age") {
                    m.age = a / 20.0;
                }
                if let Some(f) = num("Fire") {
                    m.fire = f as i32;
                }
                match v.get("CustomName") {
                    Some(Value::String(n)) => m.name = Some(n.clone()),
                    Some(Value::Null) => m.name = None,
                    _ => {}
                }
                if let Some(t) = tags {
                    m.tags = t;
                }
                // G23 : l'allure du yoroi-kake (ShowArms, Small, NoBasePlate, Invisible, DisabledSlots, Pose) et ses
                // mains (HandItems, ou equipment.mainhand / offhand).
                if m.kind == mk::YOROI_KAKE {
                    use shared::yoroikake as yk;
                    let s = m.stand.get_or_insert_with(Default::default);
                    for (key, bit) in [("ShowArms", yk::ARMS), ("Small", yk::SMALL), ("NoBasePlate", yk::NO_PLATE), ("Invisible", yk::INVISIBLE)] {
                        if let Some(b) = v.get(key).and_then(|x| x.as_bool().or_else(|| x.as_i64().map(|n| n != 0))) {
                            s.look.flags = if b { s.look.flags | bit } else { s.look.flags & !bit };
                        }
                    }
                    if let Some(d) = num("DisabledSlots") {
                        s.look.disabled = d.max(0.0) as u32;
                    }
                    if let Some(p) = v.get("Pose") {
                        for (k, key) in yk::POSE_KEYS.iter().enumerate() {
                            if let Some(a) = p.get(*key).and_then(|a| a.as_array()) {
                                for (j, x) in a.iter().take(3).enumerate() {
                                    s.look.pose[k][j] = x.as_f64().unwrap_or(0.0) as f32;
                                }
                            }
                        }
                    }
                    let hands = v.get("HandItems").and_then(|h| h.as_array()).map(|a| [a.first().cloned(), a.get(1).cloned()]).or_else(|| v.get("equipment").map(|e| [e.get("mainhand").cloned(), e.get("offhand").cloned()]));
                    if let Some([main, off]) = hands {
                        let mut read = |x: Option<Value>| x.filter(|x| x.get("id").is_some()).map(|x| stack_of(&x, &mut self.names)).transpose();
                        let (main, off) = (read(main)?, read(off)?);
                        m.hand = main;
                        m.stand.get_or_insert_with(Default::default).off = off;
                    }
                }
                // G23 : la robe d'un usagi (RabbitType, ou `variant` : 0 a 5, et 99 ou "evil" pour le kubikiri-usagi).
                let mut robe_state = None;
                if m.kind == mk::USAGI {
                    let robe = v.get("RabbitType").or_else(|| v.get("variant")).and_then(|x| match x {
                        Value::String(s) if s == "evil" || s == "kubikiri" => Some(mk::USAGI_KILLER),
                        Value::String(s) => mk::USAGI_ROBES.iter().position(|r| r == s).map(|k| k as u8),
                        x => x.as_f64().map(|n| if n as i64 == mk::USAGI_KILLER as i64 { mk::USAGI_KILLER } else { (n.max(0.0) as u8).min(5) }),
                    });
                    if let Some(r) = robe {
                        m.pet.variant = r;
                        if r == mk::USAGI_KILLER && m.name.is_none() {
                            m.name = Some(mk::USAGI_KILLER_NAME.to_string());
                        }
                        robe_state = Some(r as i16);
                    }
                }
                let (pos, yaw) = (m.pos.to_array(), m.yaw);
                self.broadcast(ServerMsg::MobPos { id, pos, yaw }, None);
                if let Some(state) = robe_state {
                    self.broadcast(ServerMsg::MobState { id, state, metier: 0 }, None);
                }
                self.kazari_write(id, v)
            }
            Ent::Drop(id) => {
                let item = v.get("Item").map(|x| stack_of(x, &mut self.names)).transpose()?;
                let d = self.drops.iter_mut().find(|d| d.id == id).ok_or("Objet introuvable")?;
                if let Some(st) = item {
                    d.stack = st;
                }
                if let Some(p) = vec3("Pos") {
                    d.pos = p;
                }
                if let Some(mv) = vec3("Motion") {
                    d.vel = mv * 20.0;
                }
                Ok(())
            }
        }
    }

    pub(crate) fn ent_write_pub(&mut self, e: Ent, v: &Value) -> Result<(), String> {
        self.ent_write(e, v)
    }

    fn block_data(&mut self, p: [i32; 3]) -> Result<Value, String> {
        let b = self.world.get(p).map_or(AIR, |x| x.0);
        let items = self.world.chests.get(&p).ok_or_else(|| format!("Ce bloc ({}) n'a pas de données", items::name(b as shared::items::Id)))?;
        Ok(json!({"id": cmd::item_word(b as shared::items::Id), "x": p[0], "y": p[1], "z": p[2], "Items": list_json(items, &self.names)}))
    }

    fn block_write(&mut self, p: [i32; 3], v: &Value) -> Result<(), String> {
        let slots = self.world.chests.get(&p).map(|s| s.len()).ok_or("Ce bloc n'a pas de données")?;
        if let Some(Value::Array(list)) = v.get("Items") {
            let mut fresh: Vec<items::Slot> = vec![None; slots];
            for it in list {
                let k = it.get("Slot").and_then(|x| x.as_u64()).ok_or("Objet sans « Slot »")? as usize;
                if k < slots {
                    fresh[k] = Some(stack_of(it, &mut self.names)?);
                }
            }
            self.world.chests.insert(p, fresh);
            self.cont_dirty.insert(p);
        }
        Ok(())
    }

    /// Lit la cible d'une sous-commande de `/donnees` (entite, bloc, stockage) ; rend aussi le nombre de mots pris.
    pub(crate) fn data_target(&mut self, id: u32, args: &[&str]) -> Result<(Target, usize), String> {
        match cmd::plain(args.first().ok_or("entite, bloc ou stockage")?).as_str() {
            "entite" | "entity" => {
                let list = self.entities(id, args.get(1).copied())?;
                if list.len() != 1 {
                    return Err("Une seule entité à la fois".into());
                }
                Ok((Target::Ent(list[0]), 2))
            }
            "bloc" | "block" => {
                let p = self.coords(id, args.get(1..4).ok_or("Il manque le bloc")?)?;
                let src = self.source(id);
                if self.dim != src.dim {
                    self.enter(src.dim);
                }
                Ok((Target::Block(p), 4))
            }
            "stockage" | "storage" => Ok((Target::Storage(args.get(1).ok_or("Il manque le nom du stockage")?.to_string()), 2)),
            other => Err(format!("Cible inconnue : {other} (entite, bloc ou stockage)")),
        }
    }

    pub(crate) fn data_read(&mut self, t: &Target) -> Result<Value, String> {
        match t {
            Target::Ent(e) => Ok(self.ent_data(*e)),
            Target::Block(p) => self.block_data(*p),
            Target::Storage(k) => Ok(self.ordres.storage.get(k).cloned().unwrap_or_else(|| json!({}))),
        }
    }

    fn data_write(&mut self, t: &Target, v: Value) -> Result<(), String> {
        match t {
            Target::Ent(e) => self.ent_write(*e, &v),
            Target::Block(p) => self.block_write(*p, &v),
            Target::Storage(k) => {
                self.ordres.storage.insert(k.clone(), v);
                self.save_ordres();
                Ok(())
            }
        }
    }

    /// /donnees lire|fusionner|modifier|retirer ...
    pub(crate) fn cmd_data(&mut self, id: u32, args: &[&str]) -> Result<String, String> {
        let usage = "/donnees lire <cible> [chemin] [échelle] | fusionner <cible> <SNBT> | modifier <cible> <chemin> set|merge|append|prepend|insert <n> value <SNBT> | retirer <cible> <chemin> ; cible : entite <sélecteur>, bloc <x y z>, stockage <nom>";
        let op = cmd::plain(args.first().ok_or(usage)?);
        let (t, used) = self.data_target(id, &args[1..])?;
        let rest = &args[1 + used..];
        match op.as_str() {
            "lire" | "get" => {
                let v = self.data_read(&t)?;
                let (shown, n) = match rest.first() {
                    Some(p) => {
                        let path = snbt::path(p)?;
                        let found = snbt::get(&v, &path).ok_or_else(|| format!("Rien en {p}"))?.clone();
                        let scale = rest.get(1).map(|s| s.parse::<f64>().map_err(|_| format!("Échelle invalide : {s}"))).transpose()?.unwrap_or(1.0);
                        let n = snbt::result(&found, scale);
                        (found, n)
                    }
                    None => (v.clone(), 1),
                };
                self.ordres.value = Some(n);
                Ok(serde_json::to_string(&shown).unwrap_or_default())
            }
            "fusionner" | "merge" => {
                let add = snbt::parse(&rest.join(" "))?;
                if !add.is_object() {
                    return Err("On fusionne un objet { ... }".into());
                }
                let mut v = self.data_read(&t)?;
                snbt::merge(&mut v, &add);
                self.data_write(&t, if matches!(t, Target::Storage(_)) { v } else { add })?;
                Ok("Données fusionnées".into())
            }
            "retirer" | "remove" => {
                let path = snbt::path(rest.first().ok_or(usage)?)?;
                let mut v = self.data_read(&t)?;
                if !snbt::remove(&mut v, &path) {
                    return Err("Rien à retirer".into());
                }
                match &t {
                    Target::Storage(_) => self.data_write(&t, v)?,
                    // Sur une creature, retirer son nom ou ses etiquettes.
                    Target::Ent(_) => {
                        let mut patch = json!({});
                        if let Some(snbt::Step::Key(k)) = path.first() {
                            patch[k.as_str()] = v.get(k.as_str()).cloned().unwrap_or(Value::Null);
                        }
                        self.data_write(&t, patch)?;
                    }
                    Target::Block(_) => self.data_write(&t, v)?,
                }
                Ok("Données retirées".into())
            }
            "modifier" | "modify" => {
                let path = snbt::path(rest.first().ok_or(usage)?)?;
                let how = cmd::plain(rest.get(1).ok_or(usage)?);
                let (index, k) = if how == "insert" { (Some(rest.get(2).and_then(|w| w.parse::<i64>().ok()).ok_or("insert <rang>")?), 3) } else { (None, 2) };
                // La valeur : « value <SNBT> » ou « from <cible> [chemin] ».
                let new = match cmd::plain(rest.get(k).ok_or(usage)?).as_str() {
                    "value" | "valeur" => snbt::parse(&rest[k + 1..].join(" "))?,
                    "from" | "depuis" => {
                        let (src, used) = self.data_target(id, &rest[k + 1..])?;
                        let sv = self.data_read(&src)?;
                        match rest.get(k + 1 + used) {
                            Some(p) => snbt::get(&sv, &snbt::path(p)?).cloned().ok_or("Rien à copier")?,
                            None => sv,
                        }
                    }
                    _ => return Err(usage.into()),
                };
                let mut v = self.data_read(&t)?;
                match how.as_str() {
                    "set" | "fixer" => snbt::set(&mut v, &path, new)?,
                    "merge" | "fusionner" => {
                        let mut cur = snbt::get(&v, &path).cloned().unwrap_or_else(|| json!({}));
                        snbt::merge(&mut cur, &new);
                        snbt::set(&mut v, &path, cur)?;
                    }
                    "append" | "prepend" | "insert" => {
                        let mut list = snbt::get(&v, &path).cloned().unwrap_or_else(|| json!([]));
                        let a = list.as_array_mut().ok_or("Ce n'est pas une liste")?;
                        match how.as_str() {
                            "append" => a.push(new),
                            "prepend" => a.insert(0, new),
                            _ => {
                                let i = index.unwrap();
                                let at = if i < 0 { a.len() as i64 + 1 + i } else { i };
                                if !(0..=a.len() as i64).contains(&at) {
                                    return Err("Rang hors de la liste".into());
                                }
                                a.insert(at as usize, new);
                            }
                        }
                        snbt::set(&mut v, &path, list)?;
                    }
                    _ => return Err(usage.into()),
                }
                let write = match (&t, path.first()) {
                    (Target::Ent(_), Some(snbt::Step::Key(top))) => json!({ top.as_str(): v[top.as_str()].clone() }),
                    _ => v,
                };
                self.data_write(&t, write)?;
                Ok("Données modifiées".into())
            }
            _ => Err(usage.into()),
        }
    }

    /// L'objet d'un emplacement.
    /// Range un nombre au bout d'un chemin (`/executer stocker ... stockage|entite|bloc`).
    pub(crate) fn data_store(&mut self, t: &Target, path: &str, v: f64, int: bool) -> Result<(), String> {
        let path = snbt::path(path)?;
        let mut cur = self.data_read(t)?;
        let n = if int { json!(v.floor() as i64) } else { json!(v) };
        snbt::set(&mut cur, &path, n)?;
        let write = match (t, path.first()) {
            (Target::Ent(_), Some(snbt::Step::Key(top))) => json!({ top.as_str(): cur[top.as_str()].clone() }),
            _ => cur,
        };
        self.data_write(t, write)
    }

    /// Combien d'objets d'un genre dans un emplacement (`conteneur.*` : tout le contenu), pour `/executer si items`.
    pub(crate) fn items_in(&self, t: &Target, slot: &str, item: &str) -> Result<i64, String> {
        let want = if item == "*" { None } else { Some(cmd::item_from(shared::selecteur::bare(item)).ok_or_else(|| format!("Objet inconnu : {item}"))?) };
        let ok = |s: &Option<Stack>| s.filter(|st| want.is_none_or(|w| w == st.id)).map_or(0, |st| st.n as i64);
        let w = cmd::plain(slot);
        if let Some(prefix) = w.strip_suffix(".*") {
            let range: Vec<usize> = match prefix {
                "conteneur" | "container" => (0..54).collect(),
                "barre" | "hotbar" => (0..9).collect(),
                "inventaire" | "inventory" => (9..36).collect(),
                "armure" | "armor" => return Ok((0..4).map(|k| self.slot_get(t, Slot::Armor(k)).map_or(0, |s| ok(&s))).sum()),
                _ => return Err(format!("Emplacements inconnus : {slot}")),
            };
            return Ok(range.into_iter().map(|k| self.slot_get(t, Slot::Inv(k)).map_or(0, |s| ok(&s))).sum());
        }
        let s = slot_from(slot).ok_or_else(|| format!("Emplacement inconnu : {slot}"))?;
        Ok(ok(&self.slot_get(t, s)?))
    }

    fn slot_get(&self, t: &Target, s: Slot) -> Result<Option<Stack>, String> {
        match t {
            Target::Ent(Ent::Player(id)) => {
                let c = self.clients.get(id).ok_or("Joueur introuvable")?;
                Ok(match s {
                    Slot::Inv(k) => *c.inv.get(k).ok_or("Emplacement hors de l'inventaire")?,
                    Slot::Armor(k) => c.armor[k],
                    Slot::MainHand => c.inv[c.sel],
                    Slot::OffHand => c.offhand,
                })
            }
            Target::Ent(Ent::Mob(id)) => {
                let m = self.mobs.iter().find(|m| m.id == *id).ok_or("Créature introuvable")?;
                Ok(match s {
                    Slot::MainHand => m.hand,
                    Slot::Armor(0) => m.head,
                    Slot::Armor(k) => m.wear[k - 1],
                    _ => return Err("Une créature n'a que ses mains et son armure".into()),
                })
            }
            Target::Block(p) => match s {
                Slot::Inv(k) => Ok(*self.world.chests.get(p).ok_or("Ce bloc n'a pas de contenu")?.get(k).ok_or("Emplacement hors du contenu")?),
                _ => Err("Un bloc n'a que des emplacements conteneur.N".into()),
            },
            _ => Err("Pas d'emplacement ici".into()),
        }
    }

    fn slot_set(&mut self, t: &Target, s: Slot, st: Option<Stack>) -> Result<(), String> {
        match t {
            Target::Ent(Ent::Player(id)) => {
                let c = self.clients.get_mut(id).ok_or("Joueur introuvable")?;
                match s {
                    Slot::Inv(k) => *c.inv.get_mut(k).ok_or("Emplacement hors de l'inventaire")? = st,
                    Slot::Armor(k) => c.armor[k] = st,
                    Slot::MainHand => c.inv[c.sel] = st,
                    Slot::OffHand => c.offhand = st,
                }
                c.inv_dirty = true;
            }
            Target::Ent(Ent::Mob(id)) => {
                let m = self.mobs.iter_mut().find(|m| m.id == *id).ok_or("Créature introuvable")?;
                match s {
                    Slot::MainHand => m.hand = st,
                    Slot::Armor(0) => m.head = st,
                    Slot::Armor(k) => m.wear[k - 1] = st,
                    _ => return Err("Une créature n'a que ses mains et son armure".into()),
                }
            }
            Target::Block(p) => {
                let Slot::Inv(k) = s else { return Err("Un bloc n'a que des emplacements conteneur.N".into()) };
                let slots = self.world.chests.get_mut(p).ok_or("Ce bloc n'a pas de contenu")?;
                *slots.get_mut(k).ok_or("Emplacement hors du contenu")? = st;
                self.cont_dirty.insert(*p);
            }
            _ => return Err("Pas d'emplacement ici".into()),
        }
        Ok(())
    }

    /// Les cibles de `/objet` : `entite <selecteur>` (plusieurs) ou `bloc <x y z>`.
    fn slot_targets(&mut self, id: u32, args: &[&str]) -> Result<(Vec<Target>, usize), String> {
        match cmd::plain(args.first().ok_or("entite ou bloc")?).as_str() {
            "entite" | "entity" => Ok((self.entities(id, args.get(1).copied())?.into_iter().map(Target::Ent).collect(), 2)),
            "bloc" | "block" => {
                let (t, n) = self.data_target(id, args)?;
                Ok((vec![t], n))
            }
            other => Err(format!("Cible inconnue : {other} (entite ou bloc)")),
        }
    }

    /// /objet remplacer <entite <cibles>|bloc <x y z>> <emplacement> avec <objet> [n] | depuis <entite|bloc ...>
    /// <emplacement> ; /objet modifier <cibles> <emplacement> <fonction JSON>
    pub(crate) fn cmd_item(&mut self, id: u32, args: &[&str]) -> Result<String, String> {
        let usage = "/objet remplacer entite <cibles>|bloc <x y z> <emplacement> avec <objet> [n] | depuis entite <cible>|bloc <x y z> <emplacement> ; /objet modifier entite|bloc ... <emplacement> <fonction JSON>";
        let op = cmd::plain(args.first().ok_or(usage)?);
        let (targets, used) = self.slot_targets(id, &args[1..])?;
        let k = 1 + used;
        let slot_w = args.get(k).ok_or(usage)?;
        let slot = slot_from(slot_w).ok_or_else(|| format!("Emplacement inconnu : {slot_w}"))?;
        let rest = &args[k + 1..];
        let mut done = 0;
        match op.as_str() {
            "remplacer" | "replace" => {
                let st = match cmd::plain(rest.first().ok_or(usage)?).as_str() {
                    "avec" | "with" => {
                        let w = rest.get(1).ok_or(usage)?;
                        let (word, comps) = shared::composants::split(w);
                        if cmd::plain(word) == "air" {
                            None
                        } else {
                            let item = cmd::item_from(shared::selecteur::bare(word)).ok_or_else(|| format!("Objet inconnu : {word}"))?;
                            let n = rest.get(2).map(|n| n.parse::<u8>().map_err(|_| format!("Nombre invalide : {n}"))).transpose()?.unwrap_or(1).clamp(1, 99);
                            let comps = comps.map(shared::composants::parse).transpose()?.unwrap_or_default();
                            let mut st = self.with_rights(Stack::new(item, n), &comps.rights);
                            for (e, l) in &comps.ench {
                                st.ench = st.ench.with(*e, *l);
                            }
                            if let Some(d) = comps.damage {
                                st.dur = items::max_dur(item).saturating_sub(d);
                            }
                            Some(st)
                        }
                    }
                    "depuis" | "from" => {
                        let (src, used) = self.slot_targets(id, &rest[1..])?;
                        let sw = rest.get(1 + used).ok_or(usage)?;
                        let ss = slot_from(sw).ok_or_else(|| format!("Emplacement inconnu : {sw}"))?;
                        self.slot_get(src.first().ok_or("Aucune source")?, ss)?
                    }
                    _ => return Err(usage.into()),
                };
                for t in &targets {
                    if self.slot_set(t, slot, st).is_ok() {
                        done += 1;
                    }
                }
            }
            "modifier" | "modify" => {
                let f = snbt::parse(&rest.join(" "))?;
                let funcs: Vec<Value> = if let Value::Array(a) = f { a } else { vec![f] };
                for t in &targets {
                    let Some(st) = self.slot_get(t, slot)? else { continue };
                    let st = self.item_functions(id, st, &funcs)?;
                    self.slot_set(t, slot, st)?;
                    done += 1;
                }
            }
            _ => return Err(usage.into()),
        }
        if done == 0 {
            return Err("Aucun emplacement n'a changé".into());
        }
        self.ordres.value = Some(done);
        Ok(format!("{done} emplacement(s) changé(s)"))
    }

    /// G28 : un nombre d'une fonction d'objet (NumberProvider) : un nombre, `constant`, `uniform` ou `binomial` ;
    /// `int` le tire entier, bornes comprises (getInt).
    pub(crate) fn loot_num(&mut self, v: &Value, int: bool) -> Result<f64, String> {
        match v {
            Value::Number(n) => Ok(if int { n.as_f64().unwrap_or(0.0).floor() } else { n.as_f64().unwrap_or(0.0) }),
            Value::Object(m) => {
                let field = |k: &str| m.get(k).ok_or_else(|| format!("Nombre sans « {k} »"));
                let guess = if m.contains_key("n") { "binomial" } else if m.contains_key("value") { "constant" } else { "uniform" };
                match m.get("type").and_then(|x| x.as_str()).map(shared::selecteur::bare).unwrap_or(guess) {
                    "constant" => self.loot_num(field("value")?, int),
                    "uniform" => {
                        let lo = self.loot_num(field("min")?, int)?;
                        let hi = self.loot_num(field("max")?, int)?;
                        Ok(if int {
                            if hi <= lo { lo } else { self.rng.range(lo as i32, hi as i32 + 1) as f64 }
                        } else {
                            lo + self.rng.d() * (hi - lo)
                        })
                    }
                    "binomial" => {
                        let n = self.loot_num(field("n")?, true)?.max(0.0) as u32;
                        let p = self.loot_num(field("p")?, false)?;
                        Ok((0..n).filter(|_| self.rng.chance(p)).count() as f64)
                    }
                    other => Err(format!("Genre de nombre inconnu : {other} (constant, uniform, binomial)")),
                }
            }
            _ => Err(format!("Nombre invalide : {v}")),
        }
    }

    /// Une suite de fonctions d'objet : l'objet passe de l'une a l'autre ; jete, il s'arrete.
    pub(crate) fn item_functions(&mut self, who: u32, st: Stack, list: &[Value]) -> Result<Option<Stack>, String> {
        let mut cur = Some(st);
        for f in list {
            cur = match cur {
                Some(st) => self.item_function(who, st, f)?,
                None => return Ok(None),
            };
        }
        Ok(cur)
    }

    /// Le filtre d'objet de `filtered` (ItemPredicate) : `items` (un nom, une liste, ou `#…` pour tous), `count`
    /// (un nombre ou `{min, max}`).
    fn item_passes(&self, st: &Stack, filt: &Value) -> Result<bool, String> {
        let names = |v: &Value| -> Vec<String> {
            match v {
                Value::String(s) => vec![s.clone()],
                Value::Array(a) => a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect(),
                _ => Vec::new(),
            }
        };
        if let Some(v) = filt.get("items") {
            let list = names(v);
            if !list.iter().any(|w| w.starts_with('#')) {
                let mut ok = false;
                for w in &list {
                    let id = cmd::item_from(shared::selecteur::bare(w)).ok_or_else(|| format!("Objet inconnu : {w}"))?;
                    ok |= id == st.id;
                }
                if !ok {
                    return Ok(false);
                }
            }
        }
        match filt.get("count") {
            Some(Value::Number(n)) => Ok(n.as_f64() == Some(st.n as f64)),
            Some(Value::Object(m)) => {
                let lo = m.get("min").and_then(|x| x.as_f64()).unwrap_or(f64::MIN);
                let hi = m.get("max").and_then(|x| x.as_f64()).unwrap_or(f64::MAX);
                Ok((lo..=hi).contains(&(st.n as f64)))
            }
            _ => Ok(true),
        }
    }

    /// Une fonction d'objet (LootItemFunctions de Minecraft 26.3), sur l'objet d'un emplacement ; `None` : l'objet
    /// est jete (`discard`, `set_count` a 0). `who` est la source de la commande (`copy_name` « this »).
    fn item_function(&mut self, who: u32, mut st: Stack, f: &Value) -> Result<Option<Stack>, String> {
        if let Value::Array(list) = f {
            return self.item_functions(who, st, list);
        }
        let name = f.get("function").and_then(|x| x.as_str()).map(shared::selecteur::bare).ok_or("Fonction sans « function »")?;
        let need = |k: &str| f.get(k).ok_or_else(|| format!("{name} sans « {k} »"));
        // Un livre qui recoit un enchantement devient un makimono (comme le livre enchante).
        let bookish = |st: Stack| if st.id == items::BOOK && !st.ench.is_empty() { Stack { id: items::MAKIMONO, ..st } } else { st };
        let names = |v: Option<&Value>| -> Option<Vec<String>> {
            match v? {
                Value::String(s) => Some(vec![s.clone()]),
                Value::Array(a) => Some(a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect()),
                _ => None,
            }
        };
        // G99 : les composants libres (lore, donnees, attributs, info-bulle, modele, butin).
        if let Some(r) = self.rights_function(who, st, name, f) {
            return r.map(Some);
        }
        // G100 : le contenu et les pages (tete, banniere, hanabi, livres, contenants, carte).
        if let Some(r) = self.content_function(who, st, name, f) {
            return r;
        }
        match name {
            "sequence" => {
                let Some(Value::Array(list)) = f.get("functions") else { return Err("sequence sans « functions »".into()) };
                return self.item_functions(who, st, list);
            }
            "filtered" => {
                let pass = self.item_passes(&st, need("item_filter")?)?;
                let branch = if pass { f.get("on_pass").or_else(|| f.get("modifier")) } else { f.get("on_fail") };
                return match branch {
                    Some(b) => self.item_function(who, st, b),
                    None => Ok(Some(st)),
                };
            }
            "discard" => return Ok(None),
            "set_count" => {
                let n = self.loot_num(need("count")?, true)?;
                let add = f.get("add").and_then(|x| x.as_bool()).unwrap_or(false);
                let n = if add { st.n as f64 + n } else { n };
                let n = n.clamp(0.0, items::max_stack(st.id) as f64) as u8;
                if n == 0 {
                    return Ok(None);
                }
                st.n = n;
            }
            "limit_count" => {
                let (lo, hi) = match need("limit")? {
                    Value::Object(m) => {
                        let lo = m.get("min").map(|v| self.loot_num(v, true)).transpose()?.unwrap_or(f64::MIN);
                        let hi = m.get("max").map(|v| self.loot_num(v, true)).transpose()?.unwrap_or(f64::MAX);
                        (lo, hi)
                    }
                    v => {
                        let n = self.loot_num(v, true)?;
                        (n, n)
                    }
                };
                let n = (st.n as f64).max(lo).min(hi).clamp(0.0, 255.0) as u8;
                if n == 0 {
                    return Ok(None);
                }
                st.n = n;
            }
            "set_damage" => {
                let d = self.loot_num(need("damage")?, false)?;
                let max = items::max_dur(st.id) as f64;
                if max > 0.0 {
                    let add = f.get("add").and_then(|x| x.as_bool()).unwrap_or(false);
                    let d = if add { st.dur as f64 / max + d } else { d };
                    st.dur = (max * d.clamp(0.0, 1.0)).round() as u16;
                }
            }
            "set_name" | "set_custom_name" | "copy_name" => {
                let text = if name == "copy_name" {
                    // Le nom de l'entite qui fait la commande (« this ») ; un bloc n'a pas de nom ici.
                    match self.clients.get(&who) {
                        Some(c) => c.name.clone(),
                        None => return Ok(Some(st)),
                    }
                } else {
                    match need("name")? {
                        Value::String(s) => s.clone(),
                        other => self.rich(0, &other.to_string()),
                    }
                };
                let text = shared::nafuda::clean(&text);
                let key = shared::nafuda::key(&text);
                if self.names.insert(key, text).is_none() {
                    self.save_names();
                }
                st.name = key;
            }
            "set_enchantments" | "enchant" => {
                let Some(Value::Object(m)) = f.get("enchantments") else { return Err("set_enchantments sans « enchantments »".into()) };
                let add = f.get("add").and_then(|x| x.as_bool()).unwrap_or(false);
                for (k, l) in m {
                    let e = cmd::ench_from(shared::selecteur::bare(k)).ok_or_else(|| format!("Enchantement inconnu : {k}"))?;
                    let n = self.loot_num(l, true)?;
                    let n = if add { st.ench.level(e) as f64 + n } else { n };
                    st.ench = st.ench.with(e, n.clamp(0.0, 255.0) as u8);
                }
                st = bookish(st);
            }
            "enchant_randomly" => {
                let only = f.get("only_compatible").and_then(|x| x.as_bool()).unwrap_or(true);
                let pool: Vec<u8> = match names(f.get("options")).filter(|l| !l.iter().any(|w| w.starts_with('#'))) {
                    Some(list) => list.iter().map(|w| cmd::ench_from(shared::selecteur::bare(w)).ok_or_else(|| format!("Enchantement inconnu : {w}"))).collect::<Result<_, _>>()?,
                    None => (0..shared::ench::COUNT).collect(),
                };
                let pool: Vec<u8> = pool.into_iter().filter(|e| !only || st.id == items::BOOK || shared::ench::fits(*e, st.id)).collect();
                if !pool.is_empty() {
                    let e = pool[self.rng.range(0, pool.len() as i32) as usize];
                    let max = shared::ench::DEFS[e as usize].max.max(1) as i32;
                    st.ench = st.ench.with(e, self.rng.range(1, max + 1) as u8);
                    st = bookish(st);
                }
            }
            "enchant_with_levels" => {
                let levels = self.loot_num(need("levels")?, true)?.max(0.0) as u32;
                // Sans « options », les enchantements de l'autel ; avec, les tresors aussi.
                let treasure = f.get("options").is_some();
                let seed = self.rng.next() as u64 | (self.rng.next() as u64) << 32;
                let got = shared::ench::with_levels_from(st.id, levels, seed, treasure);
                let keep = names(f.get("options")).filter(|l| !l.iter().any(|w| w.starts_with('#')));
                for (e, l) in got.list() {
                    let wanted = keep.as_ref().map_or(true, |list| list.iter().any(|w| cmd::ench_from(shared::selecteur::bare(w)) == Some(e)));
                    if wanted {
                        st.ench = st.ench.with(e, l);
                    }
                }
                st = bookish(st);
            }
            "set_item" => {
                let w = need("item")?.as_str().ok_or("set_item : « item » doit etre un nom")?;
                st.id = cmd::item_from(shared::selecteur::bare(w)).ok_or_else(|| format!("Objet inconnu : {w}"))?;
                st.n = st.n.min(items::max_stack(st.id));
            }
            "furnace_smelt" => {
                if let Some(out) = shared::craft::smelt(st.id) {
                    st = Stack::new(out, st.n.min(items::max_stack(out)));
                }
            }
            "set_potion" | "set_random_potion" => {
                let pool: Vec<u16> = if name == "set_potion" {
                    let w = need("id")?.as_str().ok_or("set_potion : « id » doit etre un nom")?;
                    vec![shared::potion::by_name(w).ok_or_else(|| format!("Remede inconnu : {w}"))?]
                } else {
                    match names(f.get("options")).filter(|l| !l.iter().any(|w| w.starts_with('#'))) {
                        Some(list) => list.iter().map(|w| shared::potion::by_name(w).ok_or_else(|| format!("Remede inconnu : {w}"))).collect::<Result<_, _>>()?,
                        None => (0..shared::potion::COUNT).collect(),
                    }
                };
                if !pool.is_empty() && matches!(st.id, items::POTION | items::SPLASH_POTION | items::LINGERING_POTION | items::TIPPED_ARROW) {
                    st.dur = pool[self.rng.range(0, pool.len() as i32) as usize];
                }
            }
            "set_ominous_bottle_amplifier" => {
                let a = self.loot_num(need("amplifier")?, true)?.clamp(0.0, 4.0) as u64;
                if st.id == items::OMINOUS_BOTTLE {
                    st.art = a;
                }
            }
            "set_instrument" => {
                // Les huit airs du horagai, dans l'ordre des cors de Minecraft ; les quatre premiers « regular », les
                // quatre derniers « screaming ».
                const HORNS: [&str; 8] = ["ponder_goat_horn", "sing_goat_horn", "seek_goat_horn", "feel_goat_horn", "admire_goat_horn", "call_goat_horn", "yearn_goat_horn", "dream_goat_horn"];
                let list = names(f.get("options")).ok_or("set_instrument sans « options »")?;
                let mut pool = Vec::new();
                for w in &list {
                    match shared::selecteur::bare(w.trim_start_matches('#')) {
                        "regular_goat_horns" => pool.extend(0..4),
                        "screaming_goat_horns" => pool.extend(4..8),
                        "goat_horns" => pool.extend(0..8),
                        other => pool.push(HORNS.iter().position(|h| *h == other).or_else(|| items::HORAGAI_TUNES.iter().position(|t| cmd::plain(t) == other)).ok_or_else(|| format!("Air inconnu : {w}"))? as u64),
                    }
                }
                if !pool.is_empty() && st.id == items::HORAGAI {
                    st.art = pool[self.rng.range(0, pool.len() as i32) as usize];
                }
            }
            "set_random_dyes" => {
                let rolls = self.loot_num(need("number_of_dyes")?, true)?;
                if rolls > 0.0 && shared::somekawa::dyeable(st.id) {
                    let dyes: Vec<u8> = (0..rolls as u32).map(|_| self.rng.range(0, 16) as u8).collect();
                    let rgb = shared::somekawa::mix(shared::somekawa::color(&st), &dyes);
                    st = shared::somekawa::with_color(st, rgb);
                }
            }
            "set_stew_effect" => {
                let Some(Value::Array(list)) = f.get("effects") else { return Err("set_stew_effect sans « effects »".into()) };
                if st.id == items::AYASHI_JIRU && !list.is_empty() {
                    let pick = &list[self.rng.range(0, list.len() as i32) as usize];
                    let w = pick.get("type").and_then(|x| x.as_str()).ok_or("set_stew_effect : effet sans « type »")?;
                    let kind = shared::effects::by_key(w).ok_or_else(|| format!("Effet inconnu : {w}"))?;
                    let secs = pick.get("duration").map(|d| self.loot_num(d, true)).transpose()?.unwrap_or(0.0).max(0.0);
                    let ticks = if shared::effects::DEFS[kind as usize].instant { secs } else { secs * 20.0 };
                    st.art = (kind as u64 + 1) | (ticks.min(65535.0) as u64) << 8;
                }
            }
            "set_components" => {
                let Some(Value::Object(m)) = f.get("components") else { return Err("set_components sans « components »".into()) };
                for (k, v) in m {
                    if let Some(r) = self.rights_component(st, k, v) {
                        st = r?;
                        continue;
                    }
                    let sub = match shared::selecteur::bare(k.trim_start_matches('!')) {
                        "damage" => json!({"function": "set_damage", "damage": 1.0 - v.as_f64().unwrap_or(0.0) / (items::max_dur(st.id).max(1) as f64)}),
                        "enchantments" => json!({"function": "set_enchantments", "enchantments": v.get("levels").unwrap_or(v)}),
                        "custom_name" | "item_name" => json!({"function": "set_name", "name": v}),
                        "potion_contents" => json!({"function": "set_potion", "id": v.get("potion").unwrap_or(v)}),
                        "ominous_bottle_amplifier" => json!({"function": "set_ominous_bottle_amplifier", "amplifier": v}),
                        "instrument" => json!({"function": "set_instrument", "options": v}),
                        "dyed_color" => {
                            let rgb = v.get("rgb").unwrap_or(v).as_i64().ok_or("dyed_color : couleur invalide")?;
                            if shared::somekawa::dyeable(st.id) {
                                st = shared::somekawa::with_color(st, rgb as u32 & 0xFF_FFFF);
                            }
                            continue;
                        }
                        other => return Err(format!("Composant que les objets d'Epicube ne portent pas : {other}")),
                    };
                    st = match self.item_function(who, st, &sub)? {
                        Some(st) => st,
                        None => return Ok(None),
                    };
                }
            }
            // Pas d'explosion, d'outil ni de tueur dans le contexte de /objet : sans effet, comme dans Minecraft.
            "explosion_decay" | "enchanted_count_increase" => {}
            "apply_bonus" => return Err("apply_bonus demande un outil, que /objet ne fournit pas".into()),
            other => return Err(format!("Fonction que les objets d'Epicube ne prennent pas : {other}")),
        }
        Ok(Some(st))
    }

    /// /butin <donner <joueurs> | poser <x y z> | inserer <x y z> | remplacer entite|bloc ... <emplacement>>
    /// <tuer <cible> | miner <x y z> [main|main_gauche] | peche <x y z> [main] | table <nom>>
    pub(crate) fn cmd_loot(&mut self, id: u32, args: &[&str]) -> Result<String, String> {
        let usage = "/butin donner <joueurs>|poser <x y z>|inserer <x y z>|remplacer entite|bloc ... <emplacement> tuer <cible>|miner <x y z> [main]|peche <x y z>|table <nom>";
        let to = cmd::plain(args.first().ok_or(usage)?);
        let (k, dest) = match to.as_str() {
            "donner" | "give" => (2, 0),
            "poser" | "spawn" => (4, 1),
            "inserer" | "insert" => (4, 2),
            "remplacer" | "replace" => {
                let (_, used) = self.slot_targets(id, &args[1..])?;
                (2 + used, 3)
            }
            _ => return Err(usage.into()),
        };
        let src_w = cmd::plain(args.get(k).ok_or(usage)?);
        let src = self.source(id);
        let held = |srv: &Server, w: Option<&&str>| -> Option<Stack> {
            let c = srv.clients.get(&id)?;
            match w.map(|w| cmd::plain(w)).as_deref() {
                Some("main_gauche" | "offhand") => c.offhand,
                Some("main" | "mainhand") | None => c.inv[c.sel],
                Some(_) => None,
            }
        };
        let loot: Vec<Stack> = match src_w.as_str() {
            "tuer" | "kill" => {
                let e = self.entities(id, args.get(k + 1).copied())?;
                let Some(Ent::Mob(m)) = e.first().copied() else { return Err("Seule une créature laisse un butin de mort".into()) };
                let killer = src.who.and_then(|w| if let Ent::Player(p) = w { Some(p) } else { None });
                self.kill_loot(m, killer)
            }
            "miner" | "mine" => {
                let p = self.coords(id, args.get(k + 1..k + 4).ok_or(usage)?)?;
                if self.dim != src.dim {
                    self.enter(src.dim);
                }
                let (b, meta) = self.world.get(p).unwrap_or((AIR, 0));
                let tool = held(self, args.get(k + 4));
                items::drops_by(b, meta, &mut self.rng, tool.map_or(shared::ench::Ench::NONE, |t| t.ench), tool.map(|t| t.id))
            }
            "peche" | "fish" => {
                let luck = held(self, args.get(k + 4)).map_or(0, |t| t.ench.level(shared::ench::LUCK_OF_THE_SEA) as i32);
                vec![crate::farm::fishing_loot(&mut self.rng, luck)]
            }
            "table" | "loot" => {
                let w = args.get(k + 1).ok_or(usage)?;
                let name = cmd::plain(shared::selecteur::bare(w));
                if matches!(name.as_str(), "coffre_des_epreuves" | "vault") {
                    shared::shiren::vault_loot(&mut self.rng, false)
                } else {
                    let (_, dim, table) = TABLES.iter().find(|t| t.0 == name).ok_or_else(|| format!("Table inconnue : {w}. Choix : {}, coffre_des_epreuves", TABLES.map(|t| t.0).join(", ")))?;
                    let p = [self.rng.range(-1_000_000, 1_000_000), self.rng.range(0, 300), self.rng.range(-1_000_000, 1_000_000)];
                    shared::gen::chest_loot(*dim, self.world.graine(), p, *table).into_iter().flatten().collect()
                }
            }
            other => return Err(format!("Source inconnue : {other} (tuer, miner, peche, table)")),
        };
        let n: u32 = loot.iter().map(|s| s.n as u32).sum();
        match dest {
            0 => {
                let who = self.targets(id, args.get(1))?;
                for w in &who {
                    for st in &loot {
                        self.give(*w, *st);
                    }
                }
            }
            1 => {
                let p = self.pos3(&src, &args[1..4])?;
                if self.dim != src.dim {
                    self.enter(src.dim);
                }
                for st in &loot {
                    self.spawn_drop(Vec3::from(p), Vec3::ZERO, *st, 0.5);
                }
            }
            2 => {
                let p = self.coords(id, &args[1..4])?;
                let slots = self.world.chests.get_mut(&p).ok_or("Ce bloc n'a pas de contenu")?;
                let mut left = Vec::new();
                for st in loot.iter().copied() {
                    match slots.iter_mut().find(|s| s.is_none()) {
                        Some(s) => *s = Some(st),
                        None => left.push(st),
                    }
                }
                self.cont_dirty.insert(p);
                if !left.is_empty() {
                    return Err(format!("Plus de place : {} pile(s) restent dehors", left.len()));
                }
            }
            _ => {
                let (targets, used) = self.slot_targets(id, &args[1..])?;
                let sw = args.get(1 + used).ok_or(usage)?;
                let slot = slot_from(sw).ok_or_else(|| format!("Emplacement inconnu : {sw}"))?;
                for t in &targets {
                    self.slot_set(t, slot, loot.first().copied())?;
                }
            }
        }
        self.ordres.value = Some(n as i32);
        Ok(format!("Butin : {}", if loot.is_empty() { "rien".into() } else { loot.iter().map(|s| format!("{} x {}", s.n, items::name(s.id))).collect::<Vec<_>>().join(", ") }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn player(srv: &mut Server, id: u32, name: &str, pos: [f64; 3]) {
        let (tx, _rx) = std::sync::mpsc::channel();
        let mut c = crate::Client::new(tx, pos);
        c.ready = true;
        c.name = name.into();
        srv.clients.insert(id, c);
    }

    fn held(srv: &Server) -> Option<Stack> {
        let c = &srv.clients[&1];
        c.inv[c.sel]
    }

    fn give(srv: &mut Server, st: Stack) {
        let c = srv.clients.get_mut(&1).unwrap();
        let s = c.sel;
        c.inv[s] = Some(st);
    }

    fn modify(srv: &mut Server, f: &str) -> Result<String, String> {
        srv.cmd_item(1, &["modifier", "entite", "@s", "main", f])
    }

    /// G28 : les fonctions d'objet de Minecraft sur l'objet en main : nombres tires, suites, filtres, livres
    /// enchantes, remedes, soupes, airs du horagai, teintures, objet jete ; ce que les objets ne portent pas est refuse.
    #[test]
    fn item_functions_like_minecraft() {
        let mut srv = Server::new(61, None);
        player(&mut srv, 1, "Ren", [0.5, 80.0, 0.5]);
        give(&mut srv, Stack::new(items::RAW_FISH, 10));
        modify(&mut srv, r#"{function:"set_count",count:{type:"uniform",min:2,max:4}}"#).unwrap();
        assert!((2..=4).contains(&held(&srv).unwrap().n));
        modify(&mut srv, r#"[{function:"limit_count",limit:{max:1}},{function:"furnace_smelt"}]"#).unwrap();
        assert_eq!(held(&srv).map(|s| (s.id, s.n)), shared::craft::smelt(items::RAW_FISH).map(|o| (o, 1)));
        let stone = cmd::item_word(shared::blocks::STONE as shared::items::Id);
        modify(&mut srv, &format!(r#"{{function:"filtered",item_filter:{{items:"{stone}"}},on_fail:{{function:"set_count",count:5}}}}"#)).unwrap();
        assert_eq!(held(&srv).unwrap().n, 5);
        modify(&mut srv, r#"{function:"sequence",functions:[{function:"set_count",count:{type:"binomial",n:3,p:1.0}},{function:"set_count",count:-1,add:true}]}"#).unwrap();
        assert_eq!(held(&srv).unwrap().n, 2);
        give(&mut srv, Stack::new(items::BOOK, 1));
        modify(&mut srv, r#"{function:"enchant_randomly"}"#).unwrap();
        let b = held(&srv).unwrap();
        assert!(b.id == items::MAKIMONO && !b.ench.is_empty(), "un livre enchante");
        let sword = items::TOOL_BASE + 4 * items::SWORD as items::Id + 2;
        give(&mut srv, Stack::new(sword, 1));
        modify(&mut srv, r#"{function:"enchant_with_levels",levels:30}"#).unwrap();
        assert!(!held(&srv).unwrap().ench.is_empty());
        modify(&mut srv, r#"{function:"set_damage",damage:0.5}"#).unwrap();
        assert_eq!(held(&srv).unwrap().dur, (items::max_dur(sword) as f64 * 0.5).round() as u16);
        give(&mut srv, Stack::new(items::POTION, 1));
        modify(&mut srv, r#"{function:"set_potion",id:"minecraft:long_swiftness"}"#).unwrap();
        assert_eq!(shared::potion::of(&held(&srv).unwrap()).map(|p| shared::potion::DEFS[p as usize].key), Some("rapidite_longue"));
        give(&mut srv, Stack::new(items::AYASHI_JIRU, 1));
        modify(&mut srv, r#"{function:"set_stew_effect",effects:[{type:"minecraft:night_vision",duration:7}]}"#).unwrap();
        let e = shared::ayashi::effect(held(&srv).unwrap().art).unwrap();
        assert_eq!((e.kind, e.ticks), (shared::effects::NIGHT_VISION, 140));
        give(&mut srv, Stack::new(items::HORAGAI, 1));
        modify(&mut srv, r##"{function:"set_instrument",options:"#minecraft:screaming_goat_horns"}"##).unwrap();
        assert!((4..8).contains(&held(&srv).unwrap().art));
        give(&mut srv, Stack::new(items::ARMOR_BASE, 1));
        modify(&mut srv, r#"{function:"set_components",components:{"minecraft:dyed_color":16711680}}"#).unwrap();
        assert_eq!(shared::somekawa::color(&held(&srv).unwrap()), Some(0xFF0000));
        modify(&mut srv, r#"{function:"copy_name",source:"this"}"#).unwrap();
        assert_ne!(held(&srv).unwrap().name, 0);
        modify(&mut srv, r#"{function:"discard"}"#).unwrap();
        assert!(held(&srv).is_none());
        give(&mut srv, Stack::new(items::RAW_FISH, 1));
        assert!(modify(&mut srv, r#"{function:"set_lore",lore:["a"]}"#).is_err());
        assert!(modify(&mut srv, r#"{function:"set_count",count:{type:"zigzag"}}"#).is_err());
    }
}
