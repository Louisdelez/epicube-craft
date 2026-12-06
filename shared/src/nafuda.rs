//! Les noms (G7) : la nafuda (l'etiquette de nom, NameTagItem) et le renommage a l'enclume (AnvilMenu.setItemName).
//! - Un objet renomme porte la cle de son nom (`Stack::name`) ; le serveur garde les noms sous leur cle, et les dit
//!   aux clients qui en voient.
//! - Le nom tient en 50 caracteres au plus (AnvilMenu.MAX_NAME_LENGTH), sans caractere de controle ; vide, il efface
//!   celui de l'objet.
//! - La nafuda nommee, sur une creature vivante (pas un joueur), lui donne son nom : elle ne s'en va plus, et son nom
//!   se lit au-dessus d'elle quand on la regarde. La nafuda s'use, sauf en creatif.
//! - Elle se fabrique d'un washi et d'une pepite (fer, or ou akagane), en biais (name_tag).

/// La longueur d'un nom, en caracteres.
pub const MAX_LEN: usize = 50;

/// Le nom tel qu'on le garde : sans caractere de controle, tronque a 50 caracteres.
pub fn clean(text: &str) -> String {
    text.chars().filter(|c| !c.is_control()).take(MAX_LEN).collect()
}

/// Un nom vide (que des blancs) : il efface le nom de l'objet (StringUtil.isBlank).
pub fn blank(text: &str) -> bool {
    text.trim().is_empty()
}

/// La cle d'un nom (jamais 0, qui veut dire « sans nom »).
pub fn key(name: &str) -> u64 {
    let mut h: u64 = 0x6e61_6675_6461_0001;
    for byte in name.bytes() {
        h ^= byte as u64;
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    h.max(1)
}

/// Le nom qu'aura l'objet a l'enclume, selon le champ : la cle a lui donner (0 : plus de nom), ou None s'il garde le
/// sien. `shown` : le nom qu'il montre (son nom donne, ou celui de son genre).
pub fn rename(field: &str, current: u64, shown: &str) -> Option<u64> {
    let want = if blank(field) {
        0
    } else if clean(field) == shown {
        current
    } else {
        key(&clean(field))
    };
    (want != current).then_some(want)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_and_their_keys() {
        assert_eq!(clean("Shiro\n"), "Shiro");
        assert_eq!(clean(&"a".repeat(80)).chars().count(), MAX_LEN);
        assert_ne!(key("Shiro"), key("Kuro"));
        assert_ne!(key(""), 0);
        // Le champ qui redit le nom montre ne change rien ; vide, il efface le nom donne ; autre, il renomme.
        assert_eq!(rename("Katana", 0, "Katana"), None);
        assert_eq!(rename("  ", 0, "Katana"), None);
        assert_eq!(rename("", key("Muramasa"), "Muramasa"), Some(0));
        assert_eq!(rename("Muramasa", 0, "Katana"), Some(key("Muramasa")));
        assert_eq!(rename("Muramasa", key("Muramasa"), "Muramasa"), None);
    }
}
