//! G12 : les composants d'un objet dans `/donner` et `/objet` (ItemArgument et les composants de donnees de
//! Minecraft 26.3) : `sabre_de_fer[nom="Kusanagi",enchantements={tranchant:3},usure=10,casser=pierre|terre,
//! poser_sur=herbe]`. Les noms anglais valent aussi : `custom_name`, `enchantments`, `damage`, `can_break`,
//! `can_place_on` (`{blocks:"stone"}` ou `{blocks:["stone","dirt"]}`). L'ancienne ecriture des droits
//! (`casser=pierre;poser_sur=herbe`, G11) reste lue.
use crate::aventure::Rights;
use crate::commands::{block_from, ench_from};
use crate::selecteur::{split_top, unquote};

/// Les composants lus.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Components {
    pub name: Option<String>,
    /// (enchantement, niveau)
    pub ench: Vec<(u8, u8)>,
    /// L'usure deja subie.
    pub damage: Option<u16>,
    pub rights: Rights,
    /// G18 : les recettes d'un densho (voir `kaseki`).
    pub recipes: Vec<String>,
    /// G49 : le joueur d'une tete de joueur (`profile`).
    pub profile: Option<String>,
}

/// Les mots d'une liste de blocs, quelle que soit sa forme (`a|b`, `{blocks:"a"}`, `[{blocks:["a","b"]}]`).
fn block_list(v: &str) -> Result<Vec<crate::blocks::B>, String> {
    let clean: String = v.chars().map(|c| if "{}[]\"'".contains(c) { ' ' } else { c }).collect();
    let mut out = Vec::new();
    for w in clean.split([',', '|', ' ']).map(str::trim).filter(|w| !w.is_empty()) {
        let w = w.strip_prefix("blocks:").unwrap_or(w);
        if w.is_empty() || w == "blocks:" || w == "blocks" {
            continue;
        }
        out.push(block_from(crate::selecteur::bare(w)).ok_or_else(|| format!("Bloc inconnu : {w}"))?);
    }
    Ok(out)
}

/// Un texte de nom : `"Kusanagi"`, `'"Kusanagi"'` ou `{"text":"Kusanagi"}`.
fn name_text(v: &str) -> String {
    let t = v.trim().trim_matches('\'');
    if t.starts_with('{') {
        if let Ok(j) = serde_json::from_str::<serde_json::Value>(t) {
            if let Some(s) = j.get("text").and_then(|x| x.as_str()) {
                return s.to_string();
            }
        }
    }
    unquote(t)
}

/// Lit les composants (ce qui est entre les crochets).
pub fn parse(text: &str) -> Result<Components, String> {
    let mut c = Components::default();
    for part in split_top(text, ',').iter().flat_map(|p| split_top(p, ';')) {
        let (k, v) = part.split_once('=').ok_or_else(|| format!("Composant sans valeur : {part}"))?;
        let (k, v) = (crate::commands::plain(crate::selecteur::bare(k.trim())), v.trim());
        match k.as_str() {
            "nom" | "custom_name" | "item_name" => c.name = Some(name_text(v)),
            "enchantements" | "enchantments" => {
                let inner = v.trim().trim_start_matches('{').trim_end_matches('}');
                let inner = inner.strip_prefix("levels:{").unwrap_or(inner);
                for e in split_top(inner, ',') {
                    let (n, l) = e.split_once(':').map_or((e.as_str(), "1"), |(a, b)| (a, b));
                    let n = crate::selecteur::bare(n.trim().trim_matches('"'));
                    let which = ench_from(n).ok_or_else(|| format!("Enchantement inconnu : {n}"))?;
                    let level = l.trim().trim_matches('}').parse::<u8>().map_err(|_| format!("Niveau invalide : {l}"))?;
                    c.ench.push((which, level.max(1)));
                }
            }
            "usure" | "damage" => c.damage = Some(v.parse::<u16>().map_err(|_| format!("Usure invalide : {v}"))?),
            "casser" | "can_break" | "peut_casser" => c.rights.can_break.extend(block_list(v)?),
            "poser_sur" | "can_place_on" | "peut_poser_sur" => c.rights.can_place_on.extend(block_list(v)?),
            "recettes" | "recipes" => c.recipes.extend(crate::kaseki::parse_list(v)?),
            "profil" | "profile" => {
                // G97 : `"Nom"`, `{name:"Nom"}`, ou le profil entier de /profil (`{name:"Nom",id:[I;…]}`).
                let t = v.trim();
                let n = match t.strip_prefix('{').and_then(|r| r.strip_suffix('}')) {
                    Some(inner) => split_top(inner, ',').iter().find_map(|kv| kv.split_once(':').filter(|(k, _)| matches!(k.trim(), "name" | "nom")).map(|(_, v)| unquote(v.trim()))).unwrap_or_default(),
                    None => unquote(t),
                };
                if n.is_empty() {
                    return Err("Profil sans nom".into());
                }
                c.profile = Some(n);
            }
            // G99 : lore, custom_data, attribute_modifiers, tooltip_display, custom_model_data, container_loot.
            other => {
                let val = crate::snbt::parse(v).unwrap_or_else(|_| serde_json::Value::String(unquote(v)));
                if !crate::aventure::set_component(&mut c.rights, other, &val)? {
                    return Err(format!("Composant inconnu : {other} (nom, enchantements, usure, casser, poser_sur, recettes, profil, lore, custom_data, attribute_modifiers, tooltip_display, custom_model_data, container_loot)"));
                }
            }
        }
    }
    Ok(c)
}

/// Separe un objet de ses composants : `pioche_de_fer[casser=pierre]`.
pub fn split(word: &str) -> (&str, Option<&str>) {
    match word.split_once('[') {
        Some((name, rest)) => (name, Some(rest.strip_suffix(']').unwrap_or(rest))),
        None => (word, None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::blocks::*;

    #[test]
    fn components_are_read_in_both_tongues() {
        let c = parse("nom=\"Kusanagi\",enchantements={tranchant:3,solidite:2},usure=10,casser=pierre|terre,poser_sur=herbe").unwrap();
        assert_eq!(c.name.as_deref(), Some("Kusanagi"));
        assert_eq!(c.ench.len(), 2);
        assert_eq!(c.damage, Some(10));
        assert_eq!((c.rights.can_break.clone(), c.rights.can_place_on.clone()), (vec![STONE, DIRT], vec![GRASS]));
        let e = parse("minecraft:custom_name='{\"text\":\"Ame\"}',can_break={blocks:[\"pierre\",\"terre\"]}").unwrap();
        assert_eq!(e.name.as_deref(), Some("Ame"));
        assert_eq!(e.rights.can_break, vec![STONE, DIRT]);
        assert_eq!(parse("casser=pierre;poser_sur=herbe").unwrap().rights.can_place_on, vec![GRASS]);
        assert!(parse("voler=1").is_err() && parse("enchantements={rien:1}").is_err());
        assert_eq!(split("sabre[nom=\"a b\"]"), ("sabre", Some("nom=\"a b\"")));
        assert_eq!(parse("profile=\"Shiro\"").unwrap().profile.as_deref(), Some("Shiro"));
        assert_eq!(parse("minecraft:profile={name:\"Kuro\"}").unwrap().profile.as_deref(), Some("Kuro"));
        assert_eq!(parse("profile={name:\"Kuro\",id:[I;1,-2,3,4]}").unwrap().profile.as_deref(), Some("Kuro"));
        assert_eq!(crate::dokuro::profile_label(&crate::dokuro::profile_text("Kuro")).as_deref(), Some("Tête de Kuro"));
        // G99 : les composants libres, a la maniere de Minecraft.
        let g = parse(r#"lore=["Ancienne lame"],custom_data={kura:1b},attribute_modifiers=[{type:"armor",id:"x",amount:2,operation:"add_value",slot:"chest"}],tooltip_display={hidden_components:["enchantments"]}"#).unwrap();
        assert_eq!(g.rights.lore, vec!["Ancienne lame".to_string()]);
        assert_eq!(g.rights.attributes.len(), 1);
        assert!(g.rights.hides("enchantments") && !g.rights.custom_data.is_empty());
    }
}
