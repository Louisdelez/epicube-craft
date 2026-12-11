//! Les permissions d'une partie, choisies par l'hote dans « Reglages de la partie » (la roue dentee de l'ecran Jouer)
//! et notees dans `permissions.txt` du monde. Minecraft en a une partie dans server.properties (spawn-protection,
//! allow-flight) ; Epicube va plus loin : chaque commande de triche peut etre donnee a tous, un par un.
//!
//! Le vol hors du creatif est une regle du monde (`Rules::fly`), car les joueurs doivent le savoir.
use std::collections::BTreeSet;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Perms {
    /// Tout le monde peut changer la difficulte (sinon l'hote et les operateurs seulement).
    pub difficulty_all: bool,
    /// Les joueurs qui ne sont ni l'hote ni operateurs cassent et posent des blocs.
    pub guests_build: bool,
    /// Autour du point d'apparition du monde, dans ce rayon (en blocs), seuls l'hote et les operateurs construisent
    /// (spawn-protection ; 0, aucune protection).
    pub spawn_protection: u16,
    /// Les commandes de triche que tout le monde peut lancer, meme sans triche.
    pub commands: BTreeSet<String>,
}

impl Default for Perms {
    fn default() -> Self {
        Perms { difficulty_all: true, guests_build: true, spawn_protection: 0, commands: BTreeSet::new() }
    }
}

impl Perms {
    /// Lit `permissions.txt` ; les lignes inconnues sont ignorees.
    pub fn parse(text: &str) -> Perms {
        let mut p = Perms::default();
        for line in text.lines() {
            let Some((k, v)) = line.split_once('=') else { continue };
            let (k, v) = (k.trim(), v.trim());
            let flag = v == "1" || v == "oui";
            match k {
                "difficulte_pour_tous" => p.difficulty_all = flag,
                "construction" => p.guests_build = flag,
                "protection" => p.spawn_protection = v.parse::<u16>().unwrap_or(0).min(MAX_PROTECTION),
                "commandes" => p.commands = v.split(',').map(str::trim).filter_map(|c| crate::commands::find(c).filter(|s| s.cheat)).map(|s| s.name.to_string()).collect(),
                _ => {}
            }
        }
        p
    }

    pub fn to_text(&self) -> String {
        let commands: Vec<&str> = self.commands.iter().map(String::as_str).collect();
        format!(
            "difficulte_pour_tous={}\nconstruction={}\nprotection={}\ncommandes={}\n",
            self.difficulty_all as u8,
            self.guests_build as u8,
            self.spawn_protection,
            commands.join(",")
        )
    }
}

/// Le plus grand rayon de protection.
pub const MAX_PROTECTION: u16 = 512;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn permissions_survive_the_file() {
        let mut p = Perms { difficulty_all: false, guests_build: false, spawn_protection: 16, ..Perms::default() };
        p.commands.insert("tp".into());
        p.commands.insert("heure".into());
        assert_eq!(Perms::parse(&p.to_text()), p);
        // Une commande qui n'est pas de triche (ou qui n'existe pas) ne se donne pas.
        assert!(Perms::parse("commandes=aide,inconnue,tp").commands.iter().eq(["tp"].iter()));
        assert_eq!(Perms::parse(""), Perms::default());
    }
}
