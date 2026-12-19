//! G17 : les entités techniques de Minecraft 26.3, celles des créateurs de cartes, sans corps ni esprit :
//! - le shirushi (Marker) : un repère invisible qui ne fait rien, que les commandes visent et qui garde des
//!   données (`data`) ; les joueurs ne le voient pas ;
//! - le sawari (Interaction) : une boîte invisible de `width` × `height` qu'on frappe ou qu'on touche ; elle
//!   retient qui l'a frappée (`attack`) et qui l'a touchée (`interaction`), et fait balancer le bras si `response` ;
//! - les kazari (Display) : un bloc (`block_state`), un objet (`item`) ou un texte (`text`) posé dans le monde,
//!   déplacé (`transformation` : `translation`, `scale`), tourné vers soi ou non (`billboard`) ; le texte a sa
//!   largeur de ligne, son fond, son ombre et son alignement.
//! Aucun ne bouge, ne tombe, ne prend de coup ni ne s'en va : seuls /tuer et /donnees les changent.
use crate::blocks::B;
use crate::items::Id;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

/// Les cinq genres, après le meirei-guruma.
pub const SHIRUSHI: crate::mobs::Espece = 206;
pub const SAWARI: crate::mobs::Espece = 207;
pub const KAZARI_BAN: crate::mobs::Espece = 208;
pub const KAZARI_MONO: crate::mobs::Espece = 209;
pub const KAZARI_MOJI: crate::mobs::Espece = 210;

/// Tournés comme l'entité (fixed), debout vers soi (vertical), à plat vers soi (horizontal), face à soi (center).
pub const FIXED: u8 = 0;
pub const VERTICAL: u8 = 1;
pub const HORIZONTAL: u8 = 2;
pub const CENTER: u8 = 3;
pub const BILLBOARDS: [&str; 4] = ["fixed", "vertical", "horizontal", "center"];
pub const ALIGNS: [&str; 3] = ["center", "left", "right"];

/// Ce qui porte des `Data` : les entités techniques et le wara-ningyō (G19).
pub fn carries(kind: crate::mobs::Espece) -> bool {
    is(kind) || kind == crate::kyojin::WARA_NINGYO
}

/// Ce qui ne vit pas : les entités techniques, et (G105) les entités accrochées (voir `kakeru`).
pub fn is(kind: crate::mobs::Espece) -> bool {
    (SHIRUSHI..=KAZARI_MOJI).contains(&kind) || crate::kakeru::is(kind)
}

/// Un kazari : ce qui se dessine.
pub fn display(kind: crate::mobs::Espece) -> bool {
    (KAZARI_BAN..=KAZARI_MOJI).contains(&kind)
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Data {
    /// Le bloc montré et sa meta.
    pub block: B,
    pub meta: u8,
    /// L'objet montré (0 : rien).
    pub item: Id,
    pub text: String,
    /// La largeur d'une ligne, en pixels de police (200) ; le fond (ARGB, 0x40000000) ; l'ombre ; l'alignement.
    pub line_width: i32,
    pub background: u32,
    pub shadow: bool,
    pub see_through: bool,
    pub align: u8,
    pub translation: [f32; 3],
    pub scale: [f32; 3],
    /// Les rotations avant et après l'échelle, en quaternions (x, y, z, w) : translation × gauche × échelle × droite.
    pub left_rotation: [f32; 4],
    pub right_rotation: [f32; 4],
    pub billboard: u8,
    /// La boîte du sawari, et s'il répond.
    pub width: f32,
    pub height: f32,
    pub response: bool,
    /// Qui a frappé le sawari, qui l'a touché, et à quel tick.
    pub attack: Option<(String, u64)>,
    pub interaction: Option<(String, u64)>,
    /// Les données libres (celles du shirushi surtout).
    pub data: Value,
    /// G19 : le wara-ningyō : le joueur dont il a l'aspect, sa pose, s'il est immobile, sa description (sinon
    /// « Wara-ningyō ») et si on la cache.
    pub profile: String,
    pub pose: u8,
    pub immovable: bool,
    pub description: Option<String>,
    pub hide_description: bool,
    /// G105 : une entité accrochée (voir `kakeru`) : sa case, sa peinture, la parure de l'objet exposé, si elle est
    /// fixe ou invisible.
    pub cell: [i32; 3],
    pub variant: u8,
    pub art: u64,
    pub fixed: bool,
    pub invisible: bool,
}

impl Default for Data {
    fn default() -> Data {
        Data {
            block: crate::blocks::AIR,
            meta: 0,
            item: 0,
            text: String::new(),
            line_width: 200,
            background: 0x4000_0000,
            shadow: false,
            see_through: false,
            align: 0,
            translation: [0.0; 3],
            scale: [1.0; 3],
            left_rotation: [0.0, 0.0, 0.0, 1.0],
            right_rotation: [0.0, 0.0, 0.0, 1.0],
            billboard: FIXED,
            width: 1.0,
            height: 1.0,
            response: false,
            attack: None,
            interaction: None,
            data: Value::Object(Default::default()),
            profile: String::new(),
            pose: 0,
            immovable: false,
            description: None,
            hide_description: false,
            cell: [0; 3],
            variant: 0,
            art: 0,
            fixed: false,
            invisible: false,
        }
    }
}

/// Le texte simple d'un composant de texte : une chaîne, `{"text":…,"extra":[…]}`, une liste, ou leur JSON écrit en
/// chaîne.
pub fn plain_text(v: &Value) -> String {
    match v {
        Value::String(s) => {
            let t = s.trim();
            if (t.starts_with('{') && t.ends_with('}')) || (t.starts_with('[') && t.ends_with(']')) {
                if let Ok(inner) = serde_json::from_str::<Value>(t) {
                    return plain_text(&inner);
                }
            }
            s.clone()
        }
        Value::Array(a) => a.iter().map(plain_text).collect(),
        Value::Object(o) => {
            let mut s = o.get("text").map(plain_text).unwrap_or_default();
            if let Some(Value::Array(extra)) = o.get("extra") {
                s += &extra.iter().map(plain_text).collect::<String>();
            }
            s
        }
        Value::Number(n) => n.to_string(),
        Value::Bool(b) => b.to_string(),
        Value::Null => String::new(),
    }
}

fn vec3(v: &Value) -> Option<[f32; 3]> {
    match v {
        Value::Array(a) if a.len() == 3 => Some([a[0].as_f64()? as f32, a[1].as_f64()? as f32, a[2].as_f64()? as f32]),
        Value::Number(n) => {
            let k = n.as_f64()? as f32;
            Some([k; 3])
        }
        _ => None,
    }
}

/// Une rotation : un quaternion `[x, y, z, w]`, ou `{angle, axis}` (en radians), comme Minecraft les lit.
fn quat(v: &Value) -> Option<[f32; 4]> {
    if let Some(a) = v.as_array().filter(|a| a.len() == 4) {
        let q = [a[0].as_f64()? as f32, a[1].as_f64()? as f32, a[2].as_f64()? as f32, a[3].as_f64()? as f32];
        let n = q.iter().map(|x| x * x).sum::<f32>().sqrt();
        return (n > 1e-6).then(|| q.map(|x| x / n));
    }
    let angle = v.get("angle")?.as_f64()? as f32;
    let axis = vec3(v.get("axis")?)?;
    let n = axis.iter().map(|x| x * x).sum::<f32>().sqrt();
    if n < 1e-6 {
        return None;
    }
    let s = (angle / 2.0).sin() / n;
    Some([axis[0] * s, axis[1] * s, axis[2] * s, (angle / 2.0).cos()])
}

fn word(v: &Value) -> Option<String> {
    v.as_str().map(|s| crate::commands::plain(crate::selecteur::bare(s)))
}

impl Data {
    pub fn encode(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }

    pub fn decode(text: &str) -> Data {
        serde_json::from_str(text).unwrap_or_default()
    }

    /// Prend les clés de Minecraft qu'on lui donne (/invoquer, /donnees fusionner).
    pub fn apply(&mut self, v: &Value) -> Result<(), String> {
        if let Some(b) = v.get("block_state") {
            let name = b.get("Name").and_then(word).ok_or("« block_state » sans « Name »")?;
            self.block = crate::commands::block_from(&name).ok_or_else(|| format!("Bloc inconnu : {name}"))?;
            self.meta = b.get("meta").and_then(|m| m.as_u64()).unwrap_or(0).min(255) as u8;
        }
        if let Some(it) = v.get("item") {
            let name = it.get("id").and_then(word).ok_or("Objet sans « id »")?;
            self.item = crate::commands::item_from(&name).ok_or_else(|| format!("Objet inconnu : {name}"))?;
        }
        if let Some(t) = v.get("text") {
            self.text = plain_text(t);
        }
        if let Some(n) = v.get("line_width").and_then(|x| x.as_i64()) {
            self.line_width = n.clamp(1, 32767) as i32;
        }
        if let Some(n) = v.get("background").and_then(|x| x.as_i64()) {
            self.background = n as u32;
        }
        let flag = |k: &str| v.get(k).and_then(|x| x.as_bool().or_else(|| x.as_i64().map(|n| n != 0)));
        if let Some(b) = flag("shadow") {
            self.shadow = b;
        }
        if let Some(b) = flag("see_through") {
            self.see_through = b;
        }
        if let Some(b) = flag("response") {
            self.response = b;
        }
        if let Some(a) = v.get("alignment").and_then(word) {
            self.align = ALIGNS.iter().position(|x| *x == a).ok_or_else(|| format!("Alignement inconnu : {a}"))? as u8;
        }
        if let Some(b) = v.get("billboard").and_then(word) {
            self.billboard = BILLBOARDS.iter().position(|x| *x == b).ok_or_else(|| format!("Billboard inconnu : {b}"))? as u8;
        }
        if let Some(t) = v.get("transformation") {
            // Une matrice de 16 nombres : on en garde le déplacement et l'échelle (sa diagonale).
            if let Some(m) = t.as_array().filter(|m| m.len() == 16) {
                let f = |k: usize| m[k].as_f64().unwrap_or(0.0) as f32;
                self.translation = [f(3), f(7), f(11)];
                self.scale = [f(0), f(5), f(10)];
            } else {
                if let Some(p) = t.get("translation").and_then(vec3) {
                    self.translation = p;
                }
                if let Some(s) = t.get("scale").and_then(vec3) {
                    self.scale = s;
                }
                if let Some(q) = t.get("left_rotation").and_then(quat) {
                    self.left_rotation = q;
                }
                if let Some(q) = t.get("right_rotation").and_then(quat) {
                    self.right_rotation = q;
                }
            }
        }
        if let Some(w) = v.get("width").and_then(|x| x.as_f64()) {
            self.width = w.max(0.0) as f32;
        }
        if let Some(h) = v.get("height").and_then(|x| x.as_f64()) {
            self.height = h.max(0.0) as f32;
        }
        if let Some(p) = v.get("profile") {
            self.profile = p.as_str().map(str::to_string).or_else(|| p.get("name").and_then(|n| n.as_str()).map(str::to_string)).unwrap_or_default();
        }
        if let Some(p) = v.get("pose").and_then(word) {
            self.pose = crate::kyojin::pose_of(&p).ok_or_else(|| format!("Pose inconnue : {p}"))?;
        }
        if let Some(b) = flag("immovable") {
            self.immovable = b;
        }
        if let Some(b) = flag("hide_description") {
            self.hide_description = b;
        }
        if let Some(t) = v.get("description") {
            self.description = Some(plain_text(t));
        }
        // G105 : les entités accrochées (Painting, ItemFrame).
        if let Some(w) = v.get("variant") {
            let name = w.as_str().map(crate::selecteur::bare).map(str::to_string).or_else(|| w.as_u64().map(|n| n.to_string())).unwrap_or_default();
            self.variant = crate::kakeru::variant_of(&name).ok_or_else(|| format!("Peinture inconnue : {name}"))? as u8;
        }
        if let Some(n) = v.get("facing").and_then(|x| x.as_u64()) {
            self.meta = crate::kakeru::painting_meta(*crate::kakeru::FACING2.get(n as usize).ok_or("« facing » va de 0 à 3")?);
        }
        if let Some(n) = v.get("Facing").and_then(|x| x.as_u64()) {
            let d = *crate::kakeru::FACING3.get(n as usize).ok_or("« Facing » va de 0 à 5")?;
            self.meta = crate::tokonoma::meta(d, crate::tokonoma::turn(self.meta));
        }
        if let Some(n) = v.get("ItemRotation").and_then(|x| x.as_i64()) {
            self.meta = crate::tokonoma::meta(crate::tokonoma::face(self.meta), n.rem_euclid(8) as u8);
        }
        if let Some(it) = v.get("Item") {
            self.art = 0;
            self.item = match it.get("id").and_then(word) {
                Some(name) => crate::commands::item_from(&name).ok_or_else(|| format!("Objet inconnu : {name}"))?,
                None => 0,
            };
        }
        if let Some(b) = flag("Fixed") {
            self.fixed = b;
        }
        if let Some(b) = flag("Invisible") {
            self.invisible = b;
        }
        if let Some(p) = v.get("block_pos").and_then(|p| p.as_array()).filter(|p| p.len() == 3) {
            for (k, x) in p.iter().enumerate() {
                self.cell[k] = x.as_i64().ok_or("« block_pos » : trois entiers")? as i32;
            }
        }
        if let Some(d) = v.get("data") {
            if let (Value::Object(old), Value::Object(new)) = (&mut self.data, d) {
                for (k, x) in new {
                    old.insert(k.clone(), x.clone());
                }
            } else {
                self.data = d.clone();
            }
        }
        Ok(())
    }

    /// Ses clés, comme les lit /donnees.
    pub fn write(&self, kind: crate::mobs::Espece, v: &mut Value) {
        let at = |who: &Option<(String, u64)>| who.as_ref().map(|(p, t)| json!({"player": p, "timestamp": t}));
        match kind {
            SHIRUSHI => {}
            // G105 : les entités accrochées.
            crate::kakeru::KAKEJIKU => {
                v["block_pos"] = json!(self.cell);
                v["facing"] = json!(crate::kakeru::FACING2.iter().position(|q| *q == crate::kakeru::face(kind, self)).unwrap_or(0));
                v["variant"] = json!(crate::kakeru::variant_word(self.variant as usize));
            }
            k if crate::kakeru::frame(k) => {
                v["block_pos"] = json!(self.cell);
                v["Facing"] = json!(crate::kakeru::FACING3.iter().position(|q| *q == crate::kakeru::face(kind, self)).unwrap_or(0));
                v["ItemRotation"] = json!(crate::tokonoma::turn(self.meta));
                v["Fixed"] = json!(self.fixed);
                v["Invisible"] = json!(self.invisible);
                if self.item != 0 {
                    v["Item"] = json!({"id": crate::commands::item_word(self.item), "count": 1});
                }
            }
            crate::kyojin::WARA_NINGYO => {
                if !self.profile.is_empty() {
                    v["profile"] = json!(self.profile);
                }
                v["pose"] = json!(crate::kyojin::POSES[self.pose.min(4) as usize]);
                v["immovable"] = json!(self.immovable);
                if let Some(d) = &self.description {
                    v["description"] = json!(d);
                }
                if self.hide_description {
                    v["hide_description"] = json!(true);
                }
            }
            SAWARI => {
                v["width"] = json!(self.width);
                v["height"] = json!(self.height);
                v["response"] = json!(self.response);
                if let Some(a) = at(&self.attack) {
                    v["attack"] = a;
                }
                if let Some(i) = at(&self.interaction) {
                    v["interaction"] = i;
                }
            }
            _ => {
                v["billboard"] = json!(BILLBOARDS[self.billboard.min(3) as usize]);
                v["transformation"] = json!({"translation": self.translation, "scale": self.scale, "left_rotation": self.left_rotation, "right_rotation": self.right_rotation});
            }
        }
        match kind {
            KAZARI_BAN => v["block_state"] = json!({"Name": crate::commands::item_word(self.block as Id), "meta": self.meta}),
            KAZARI_MONO if self.item != 0 => v["item"] = json!({"id": crate::commands::item_word(self.item), "count": 1}),
            KAZARI_MOJI => {
                v["text"] = json!(self.text);
                v["line_width"] = json!(self.line_width);
                v["background"] = json!(self.background as i32);
                v["shadow"] = json!(self.shadow);
                v["see_through"] = json!(self.see_through);
                v["alignment"] = json!(ALIGNS[self.align.min(2) as usize]);
            }
            _ => {}
        }
        if self.data.as_object().is_some_and(|o| !o.is_empty()) || !self.data.is_object() {
            v["data"] = self.data.clone();
        }
    }

    /// La boîte qu'on vise (demi-largeur, hauteur) : seul le sawari en a une.
    pub fn hitbox(&self, kind: crate::mobs::Espece) -> Option<(f32, f32)> {
        (kind == SAWARI && self.width > 0.0 && self.height > 0.0).then_some((self.width / 2.0, self.height))
    }

    /// Les lignes du texte, coupées à `line_width` (mesurée par `width` en pixels de police), et aux retours.
    pub fn lines(&self, width: impl Fn(&str) -> f32) -> Vec<String> {
        let max = self.line_width.max(1) as f32;
        let mut out = Vec::new();
        for para in self.text.split('\n') {
            let mut line = String::new();
            for w in para.split(' ') {
                let next = if line.is_empty() { w.to_string() } else { format!("{line} {w}") };
                if !line.is_empty() && width(&next) > max {
                    out.push(std::mem::take(&mut line));
                    line = w.to_string();
                } else {
                    line = next;
                }
            }
            out.push(line);
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn technical_entities_read_minecraft_keys() {
        let mut d = Data::default();
        let v: Value = crate::snbt::parse(r#"{text:'{"text":"Bonjour","extra":[{"text":" Edo"}]}',billboard:"center",alignment:"left",line_width:50,transformation:{translation:[0f,1f,0f],scale:[2f,2f,2f]},data:{tour:3}}"#).unwrap();
        d.apply(&v).unwrap();
        assert_eq!(d.text, "Bonjour Edo");
        assert_eq!((d.billboard, d.align, d.line_width), (CENTER, 1, 50));
        assert_eq!((d.translation, d.scale), ([0.0, 1.0, 0.0], [2.0; 3]));
        assert_eq!(d.data["tour"], json!(3));
        let v: Value = crate::snbt::parse(r#"{transformation:{left_rotation:{angle:3.1415927f,axis:[0f,2f,0f]},right_rotation:[0f,0f,0f,2f],translation:[0f,1f,0f],scale:[2f,2f,2f]}}"#).unwrap();
        d.apply(&v).unwrap();
        assert!((d.left_rotation[1] - 1.0).abs() < 1e-5 && d.left_rotation[3].abs() < 1e-5, "un demi-tour autour de y");
        assert_eq!(d.right_rotation, [0.0, 0.0, 0.0, 1.0]);
        assert_eq!(Data::decode(&d.encode()), d);
        // Le bloc et l'objet par leur nom.
        let v: Value = crate::snbt::parse(r#"{block_state:{Name:"minecraft:pierre"},item:{id:"pierre"}}"#).unwrap();
        d.apply(&v).unwrap();
        assert_eq!(d.block, crate::blocks::STONE);
        assert_eq!(d.item, crate::blocks::STONE as Id);
        assert!(d.apply(&crate::snbt::parse(r#"{billboard:"travers"}"#).unwrap()).is_err());
        // Les lignes se coupent à la largeur.
        let d = Data { text: "un deux trois\nquatre".into(), line_width: 9, ..Default::default() };
        assert_eq!(d.lines(|s| s.chars().count() as f32), vec!["un deux", "trois", "quatre"]);
        // Seul le sawari se vise.
        assert_eq!(Data { width: 2.0, height: 3.0, ..Default::default() }.hitbox(SAWARI), Some((1.0, 3.0)));
        assert_eq!(Data::default().hitbox(KAZARI_BAN), None);
        let mut out = json!({});
        Data { attack: Some(("Hana".into(), 40)), ..Default::default() }.write(SAWARI, &mut out);
        assert_eq!(out["attack"]["player"], json!("Hana"));
    }
}
