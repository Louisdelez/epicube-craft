//! G12 : les donnees des commandes (`/donnees`, la commande /data de Minecraft 26.3) : le SNBT de Minecraft
//! (`{Health:20f,Tags:["a","b"],Pos:[1.0d,2.0d,3.0d]}`, TagParser) lu en valeur JSON, et les chemins
//! (`Inventory[0].id`, `Pos[-1]`, NbtPathArgument) qui y menent.
use serde_json::{Map, Number, Value};

struct P<'a> {
    s: &'a [u8],
    i: usize,
}

impl P<'_> {
    fn ws(&mut self) {
        while self.i < self.s.len() && (self.s[self.i] as char).is_whitespace() {
            self.i += 1;
        }
    }
    fn peek(&mut self) -> Option<u8> {
        self.ws();
        self.s.get(self.i).copied()
    }
    fn eat(&mut self, c: u8) -> bool {
        if self.peek() == Some(c) {
            self.i += 1;
            true
        } else {
            false
        }
    }
    fn quoted(&mut self) -> Result<String, String> {
        let q = self.s[self.i];
        self.i += 1;
        let mut out = Vec::new();
        while self.i < self.s.len() {
            let c = self.s[self.i];
            self.i += 1;
            if c == b'\\' && self.i < self.s.len() {
                out.push(self.s[self.i]);
                self.i += 1;
            } else if c == q {
                return String::from_utf8(out).map_err(|_| "Texte invalide".to_string());
            } else {
                out.push(c);
            }
        }
        Err("Guillemet non fermé".into())
    }
    fn word(&mut self) -> String {
        self.word_of("_-.+:")
    }
    fn word_of(&mut self, extra: &str) -> String {
        let start = self.i;
        while self.i < self.s.len() && {
            let c = self.s[self.i] as char;
            c.is_alphanumeric() || extra.contains(c) || !c.is_ascii()
        } {
            self.i += 1;
        }
        String::from_utf8_lossy(&self.s[start..self.i]).into_owned()
    }
    fn key(&mut self) -> Result<String, String> {
        match self.peek() {
            Some(b'"') | Some(b'\'') => self.quoted(),
            _ => {
                let w = self.word_of("_-.+");
                if w.is_empty() {
                    return Err("Clé attendue".into());
                }
                Ok(w)
            }
        }
    }
    fn value(&mut self) -> Result<Value, String> {
        match self.peek().ok_or("Valeur attendue")? {
            b'{' => {
                self.i += 1;
                let mut map = Map::new();
                if self.eat(b'}') {
                    return Ok(Value::Object(map));
                }
                loop {
                    let k = self.key()?;
                    if !self.eat(b':') {
                        return Err(format!("« : » attendu après {k}"));
                    }
                    let v = self.value()?;
                    map.insert(k, v);
                    if self.eat(b',') {
                        continue;
                    }
                    if self.eat(b'}') {
                        return Ok(Value::Object(map));
                    }
                    return Err("« , » ou « } » attendu".into());
                }
            }
            b'[' => {
                self.i += 1;
                // Un tableau type : [B;1b,2b], [I;1,2], [L;1l].
                if let (Some(t), Some(b';')) = (self.s.get(self.i).copied(), self.s.get(self.i + 1).copied()) {
                    if matches!(t, b'B' | b'I' | b'L') {
                        self.i += 2;
                    }
                }
                let mut list = Vec::new();
                if self.eat(b']') {
                    return Ok(Value::Array(list));
                }
                loop {
                    list.push(self.value()?);
                    if self.eat(b',') {
                        continue;
                    }
                    if self.eat(b']') {
                        return Ok(Value::Array(list));
                    }
                    return Err("« , » ou « ] » attendu".into());
                }
            }
            b'"' | b'\'' => self.quoted().map(Value::String),
            _ => {
                let w = self.word();
                if w.is_empty() {
                    return Err("Valeur attendue".into());
                }
                Ok(scalar(&w))
            }
        }
    }
}

/// Un mot sans guillemets : un booleen, un nombre (avec ou sans suffixe b, s, l, f, d), sinon un texte.
fn scalar(w: &str) -> Value {
    match w {
        "true" => return Value::Bool(true),
        "false" => return Value::Bool(false),
        _ => {}
    }
    let body = w.strip_suffix(['b', 'B', 's', 'S', 'l', 'L', 'f', 'F', 'd', 'D']).unwrap_or(w);
    if let Ok(i) = body.parse::<i64>() {
        if !w.ends_with(['f', 'F', 'd', 'D']) {
            return Value::Number(i.into());
        }
    }
    if let Ok(f) = body.parse::<f64>() {
        if let Some(n) = Number::from_f64(f) {
            return Value::Number(n);
        }
    }
    Value::String(w.to_string())
}

/// Lit du SNBT (ou du JSON).
pub fn parse(text: &str) -> Result<Value, String> {
    let mut p = P { s: text.as_bytes(), i: 0 };
    let v = p.value()?;
    p.ws();
    if p.i != p.s.len() {
        return Err(format!("Texte en trop : {}", &text[p.i..]));
    }
    Ok(v)
}

/// Un pas de chemin : une cle, ou un rang dans une liste (negatif : depuis la fin).
#[derive(Clone, Debug, PartialEq)]
pub enum Step {
    Key(String),
    Index(i64),
}

/// Lit un chemin : `a.b[0].c`, `Pos[-1]`.
pub fn path(text: &str) -> Result<Vec<Step>, String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '.' => {
                if !cur.is_empty() {
                    out.push(Step::Key(std::mem::take(&mut cur)));
                }
            }
            '[' => {
                if !cur.is_empty() {
                    out.push(Step::Key(std::mem::take(&mut cur)));
                }
                let mut n = String::new();
                for d in chars.by_ref() {
                    if d == ']' {
                        break;
                    }
                    n.push(d);
                }
                out.push(Step::Index(n.trim().parse().map_err(|_| format!("Rang invalide : [{n}]"))?));
            }
            '"' => {
                for d in chars.by_ref() {
                    if d == '"' {
                        break;
                    }
                    cur.push(d);
                }
            }
            c => cur.push(c),
        }
    }
    if !cur.is_empty() {
        out.push(Step::Key(cur));
    }
    if out.is_empty() {
        return Err("Chemin vide".into());
    }
    Ok(out)
}

fn index(len: usize, i: i64) -> Option<usize> {
    let k = if i < 0 { len as i64 + i } else { i };
    (0..len as i64).contains(&k).then_some(k as usize)
}

pub fn get<'a>(v: &'a Value, p: &[Step]) -> Option<&'a Value> {
    let mut cur = v;
    for s in p {
        cur = match (s, cur) {
            (Step::Key(k), Value::Object(m)) => m.get(k)?,
            (Step::Index(i), Value::Array(a)) => &a[index(a.len(), *i)?],
            _ => return None,
        };
    }
    Some(cur)
}

/// Met une valeur au bout d'un chemin (les objets manquants se creent).
pub fn set(v: &mut Value, p: &[Step], new: Value) -> Result<(), String> {
    let Some((last, head)) = p.split_last() else { return Err("Chemin vide".into()) };
    let mut cur = v;
    for s in head {
        cur = match s {
            Step::Key(k) => {
                if !cur.is_object() {
                    *cur = Value::Object(Map::new());
                }
                cur.as_object_mut().unwrap().entry(k.clone()).or_insert(Value::Object(Map::new()))
            }
            Step::Index(i) => {
                let a = cur.as_array_mut().ok_or("Pas une liste")?;
                let k = index(a.len(), *i).ok_or("Rang hors de la liste")?;
                &mut a[k]
            }
        };
    }
    match last {
        Step::Key(k) => {
            if !cur.is_object() {
                *cur = Value::Object(Map::new());
            }
            cur.as_object_mut().unwrap().insert(k.clone(), new);
        }
        Step::Index(i) => {
            let a = cur.as_array_mut().ok_or("Pas une liste")?;
            let k = index(a.len(), *i).ok_or("Rang hors de la liste")?;
            a[k] = new;
        }
    }
    Ok(())
}

/// Retire ce qui est au bout d'un chemin ; vrai si quelque chose est parti.
pub fn remove(v: &mut Value, p: &[Step]) -> bool {
    let Some((last, head)) = p.split_last() else { return false };
    let mut cur = v;
    for s in head {
        let next = match (s, cur) {
            (Step::Key(k), Value::Object(m)) => m.get_mut(k),
            (Step::Index(i), Value::Array(a)) => {
                let len = a.len();
                index(len, *i).and_then(move |k| a.get_mut(k))
            }
            _ => None,
        };
        match next {
            Some(n) => cur = n,
            None => return false,
        }
    }
    match (last, cur) {
        (Step::Key(k), Value::Object(m)) => m.remove(k).is_some(),
        (Step::Index(i), Value::Array(a)) => match index(a.len(), *i) {
            Some(k) => {
                a.remove(k);
                true
            }
            None => false,
        },
        _ => false,
    }
}

/// Fusionne un objet dans un autre (les objets se fusionnent en profondeur, le reste se remplace).
pub fn merge(into: &mut Value, from: &Value) {
    match (into, from) {
        (Value::Object(a), Value::Object(b)) => {
            for (k, v) in b {
                match a.get_mut(k) {
                    Some(x) if x.is_object() && v.is_object() => merge(x, v),
                    _ => {
                        a.insert(k.clone(), v.clone());
                    }
                }
            }
        }
        (a, b) => *a = b.clone(),
    }
}

/// La valeur entiere que rend un `/donnees lire` (MC : un nombre, la taille d'une liste, d'un objet ou d'un texte).
pub fn result(v: &Value, scale: f64) -> i32 {
    match v {
        Value::Number(n) => (n.as_f64().unwrap_or(0.0) * scale).floor() as i32,
        Value::Bool(b) => *b as i32,
        Value::String(s) => s.chars().count() as i32,
        Value::Array(a) => a.len() as i32,
        Value::Object(m) => m.len() as i32,
        Value::Null => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snbt_and_paths() {
        let v = parse("{Health:20f,Tags:[\"a\",'b'],Pos:[1.5d,2d,-3.0d],Bytes:[B;1b,2b],name:Kai,ok:true,n:3}").unwrap();
        assert_eq!(v["Health"], serde_json::json!(20.0));
        assert_eq!(v["Tags"][1], "b");
        assert_eq!(v["Bytes"], serde_json::json!([1, 2]));
        assert_eq!((v["name"].as_str(), v["ok"].as_bool(), v["n"].as_i64()), (Some("Kai"), Some(true), Some(3)));
        let p = path("Pos[-1]").unwrap();
        assert_eq!(get(&v, &p), Some(&serde_json::json!(-3.0)));
        let mut w = v.clone();
        set(&mut w, &path("a.b[0]").unwrap_or_default(), Value::Null).unwrap_err();
        set(&mut w, &path("a.b").unwrap(), serde_json::json!([5])).unwrap();
        assert_eq!(get(&w, &path("a.b[0]").unwrap()), Some(&serde_json::json!(5)));
        assert!(remove(&mut w, &path("Tags[0]").unwrap()));
        assert_eq!(w["Tags"], serde_json::json!(["b"]));
        merge(&mut w, &parse("{a:{c:1},Health:5}").unwrap());
        assert_eq!((w["a"]["b"][0].as_i64(), w["a"]["c"].as_i64(), w["Health"].as_i64()), (Some(5), Some(1), Some(5)));
        assert_eq!((result(&w["Tags"], 1.0), result(&serde_json::json!(2.75), 10.0)), (1, 27));
        assert!(parse("{a:").is_err() && parse("{a:1} x").is_err());
    }
}
