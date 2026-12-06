//! G11 : les droits d'aventure d'un objet (les composants `can_break` et `can_place_on` de Minecraft 26.3,
//! AdventureModePredicate). En mode aventure, on ne casse un bloc qu'avec un objet qui le permet, et on ne pose un bloc
//! que contre un bloc que l'objet nomme.
//!
//! Un objet porte la cle de ses droits (`Stack::rights`) ; le texte des droits se garde avec les noms (`noms.bin`) et
//! va aux clients de la meme facon. Il s'ecrit `casser=pierre|terre;poser_sur=herbe` (les noms de blocs de
//! `/poser`, ou leur nom anglais), et se donne avec `/donner` : `/donner pioche_de_fer[casser=pierre] 1`.
use crate::blocks::B;

/// Les droits d'un objet.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Rights {
    /// Les blocs qu'il casse en aventure (can_break).
    pub can_break: Vec<B>,
    /// Les blocs contre lesquels il se pose en aventure (can_place_on).
    pub can_place_on: Vec<B>,
}

impl Rights {
    pub fn is_empty(&self) -> bool {
        self.can_break.is_empty() && self.can_place_on.is_empty()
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

/// Lit des droits (`casser=...;poser_sur=...`, separes par `;` ou `,`).
pub fn parse(text: &str) -> Result<Rights, String> {
    let mut r = Rights::default();
    for part in text.split([';', ',']).map(str::trim).filter(|p| !p.is_empty()) {
        let (k, v) = part.split_once('=').ok_or_else(|| format!("Droit mal ecrit : {part} (casser=... ou poser_sur=...)"))?;
        let blocks = v.split('|').map(str::trim).filter(|w| !w.is_empty()).map(|w| crate::commands::block_from(w).ok_or_else(|| format!("Bloc inconnu : {w}"))).collect::<Result<Vec<B>, String>>()?;
        match crate::commands::plain(k).as_str() {
            "casser" | "can_break" | "peut_casser" => r.can_break.extend(blocks),
            "poser_sur" | "can_place_on" | "peut_poser_sur" => r.can_place_on.extend(blocks),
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
        // L'objet qui porte des droits les garde a l'ecriture.
        let st = crate::items::Stack { rights: key(&r), ..crate::items::Stack::new(crate::items::STICK, 3) };
        let back: crate::items::Stack = bincode::deserialize(&bincode::serialize(&st).unwrap()).unwrap();
        assert_eq!(back, st);
    }
}
