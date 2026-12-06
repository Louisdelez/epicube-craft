//! G12 : le texte riche des commandes (`/texte`, la commande /tellraw de Minecraft 26.3, et les titres, barres et
//! noms d'equipe) : les composants JSON (`"texte"`, `{"text":"…","color":"red"}`, des listes, `extra`, `selector`,
//! `score`, `bold`…) deviennent une ligne a codes : `§` suivi d'un chiffre hexadecimal (les seize couleurs de
//! Minecraft), de `#RRGGBB`, ou de `r` (retour a la couleur de depart). Le client dessine chaque morceau de sa couleur.

/// Les seize couleurs nommees (ChatFormatting), avec leur nom francais et leur teinte.
pub const COLORS: [(&str, &str, [f32; 3]); 16] = [
    ("black", "noir", [0.0, 0.0, 0.0]),
    ("dark_blue", "bleu_fonce", [0.0, 0.0, 0.667]),
    ("dark_green", "vert_fonce", [0.0, 0.667, 0.0]),
    ("dark_aqua", "cyan_fonce", [0.0, 0.667, 0.667]),
    ("dark_red", "rouge_fonce", [0.667, 0.0, 0.0]),
    ("dark_purple", "violet", [0.667, 0.0, 0.667]),
    ("gold", "or", [1.0, 0.667, 0.0]),
    ("gray", "gris", [0.667, 0.667, 0.667]),
    ("dark_gray", "gris_fonce", [0.333, 0.333, 0.333]),
    ("blue", "bleu", [0.333, 0.333, 1.0]),
    ("green", "vert", [0.333, 1.0, 0.333]),
    ("aqua", "cyan", [0.333, 1.0, 1.0]),
    ("red", "rouge", [1.0, 0.333, 0.333]),
    ("light_purple", "rose", [1.0, 0.333, 1.0]),
    ("yellow", "jaune", [1.0, 1.0, 0.333]),
    ("white", "blanc", [1.0, 1.0, 1.0]),
];

/// Le code d'une couleur nommee ou `#RRGGBB`.
pub fn color_code(name: &str) -> Option<String> {
    let n = crate::commands::plain(name.trim());
    if let Some(hex) = n.strip_prefix('#') {
        return (hex.len() == 6 && hex.chars().all(|c| c.is_ascii_hexdigit())).then(|| format!("§#{hex}"));
    }
    COLORS.iter().position(|c| c.0 == n || c.1 == n).map(|i| format!("§{:x}", i))
}

/// La teinte d'un code (sans le `§`) : un chiffre hexadecimal ou `#RRGGBB`.
pub fn tint(code: &str) -> Option<[f32; 3]> {
    if let Some(hex) = code.strip_prefix('#') {
        let v = u32::from_str_radix(hex, 16).ok()?;
        return Some([((v >> 16) & 255) as f32 / 255.0, ((v >> 8) & 255) as f32 / 255.0, (v & 255) as f32 / 255.0]);
    }
    let i = u8::from_str_radix(code, 16).ok()?;
    COLORS.get(i as usize).map(|c| c.2)
}

/// Les morceaux d'une ligne : (teinte, ou None pour la couleur de depart ; texte).
pub fn segments(text: &str) -> Vec<(Option<[f32; 3]>, String)> {
    let mut out: Vec<(Option<[f32; 3]>, String)> = vec![(None, String::new())];
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '§' {
            out.last_mut().unwrap().1.push(c);
            continue;
        }
        let next = match chars.next() {
            Some(n) => n,
            None => break,
        };
        let tint = match next {
            'r' => None,
            '#' => {
                let hex: String = (0..6).filter_map(|_| chars.next()).collect();
                tint(&format!("#{hex}"))
            }
            h if h.is_ascii_hexdigit() => tint(&h.to_string()),
            // Les styles (gras, italique...) ne changent pas la couleur.
            _ => out.last().unwrap().0,
        };
        out.push((tint, String::new()));
    }
    out.into_iter().filter(|s| !s.1.is_empty()).collect()
}

/// La ligne sans ses codes.
pub fn strip(text: &str) -> String {
    segments(text).into_iter().map(|s| s.1).collect()
}

/// Ce que le serveur sait resoudre dans un composant : les noms d'un selecteur, un score.
pub trait Resolver {
    fn selector(&mut self, sel: &str) -> String;
    fn score(&mut self, name: &str, objective: &str) -> String;
}

/// Un composant JSON (deja lu) en ligne a codes.
pub fn render(v: &serde_json::Value, r: &mut dyn Resolver) -> String {
    let mut out = String::new();
    walk(v, None, r, &mut out);
    out
}

/// Lit un composant (JSON, ou texte brut s'il n'en est pas) et le rend.
pub fn render_text(text: &str, r: &mut dyn Resolver) -> String {
    match serde_json::from_str::<serde_json::Value>(text.trim()) {
        Ok(v) => render(&v, r),
        Err(_) => text.to_string(),
    }
}

fn walk(v: &serde_json::Value, inherited: Option<&str>, r: &mut dyn Resolver, out: &mut String) {
    use serde_json::Value as V;
    match v {
        V::String(s) => {
            if let Some(c) = inherited {
                out.push_str(c);
            }
            out.push_str(s);
        }
        V::Number(n) => out.push_str(&n.to_string()),
        V::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        // Une liste : le premier element donne son style aux suivants.
        V::Array(list) => {
            let first_color = list.first().and_then(|f| f.get("color")).and_then(|c| c.as_str()).and_then(color_code);
            for (k, item) in list.iter().enumerate() {
                let inh = if k == 0 { inherited.map(str::to_string) } else { first_color.clone().or(inherited.map(str::to_string)) };
                walk(item, inh.as_deref(), r, out);
            }
        }
        V::Object(map) => {
            let own = map.get("color").and_then(|c| c.as_str()).and_then(color_code);
            let color = own.or(inherited.map(str::to_string));
            if let Some(c) = &color {
                out.push_str(c);
            }
            if let Some(t) = map.get("text").and_then(|t| t.as_str()) {
                out.push_str(t);
            } else if let Some(s) = map.get("selector").and_then(|t| t.as_str()) {
                out.push_str(&r.selector(s));
            } else if let Some(sc) = map.get("score") {
                let name = sc.get("name").and_then(|x| x.as_str()).unwrap_or("");
                let obj = sc.get("objective").and_then(|x| x.as_str()).unwrap_or("");
                out.push_str(&r.score(name, obj));
            } else if let Some(t) = map.get("translate").and_then(|t| t.as_str()) {
                out.push_str(map.get("fallback").and_then(|f| f.as_str()).unwrap_or(t));
            } else if let Some(k) = map.get("keybind").and_then(|t| t.as_str()) {
                out.push_str(k);
            }
            if let Some(V::Array(extra)) = map.get("extra") {
                for e in extra {
                    walk(e, color.as_deref(), r, out);
                }
            }
            if color.is_some() && inherited.is_none() {
                out.push_str("§r");
            } else if let Some(c) = inherited {
                out.push_str(c);
            }
        }
        V::Null => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct R;
    impl Resolver for R {
        fn selector(&mut self, _: &str) -> String {
            "Aiko".into()
        }
        fn score(&mut self, name: &str, obj: &str) -> String {
            format!("{name}:{obj}")
        }
    }

    #[test]
    fn components_become_colored_lines() {
        assert_eq!(render_text("\"bonjour\"", &mut R), "bonjour");
        let line = render_text(r#"[{"text":"Salut ","color":"gold"},{"selector":"@p"},{"text":" !","color":"rouge"}]"#, &mut R);
        assert_eq!(strip(&line), "Salut Aiko !");
        let seg = segments(&line);
        assert_eq!(seg[0], (Some([1.0, 0.667, 0.0]), "Salut ".to_string()));
        assert_eq!(seg.last().unwrap().0, Some([1.0, 0.333, 0.333]));
        assert_eq!(strip(&render_text(r#"{"text":"a","extra":[{"score":{"name":"Ren","objective":"pts"}}]}"#, &mut R)), "aRen:pts");
        assert_eq!(color_code("#FF8800").as_deref(), Some("§#ff8800"));
        assert_eq!(segments("§#ff8800x")[0].0, Some([1.0, 136.0 / 255.0, 0.0]));
        assert_eq!(render_text("pas du json", &mut R), "pas du json");
    }
}
