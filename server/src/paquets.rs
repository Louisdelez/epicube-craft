//! G101 : les paquets de donnees, et `/paquet` (la commande `/datapack` de Minecraft 26.3 : DataPackCommand,
//! PackRepository). Un paquet est un dossier `paquets/<nom>/` a cote du monde, decrit par `paquet.json`
//! (`{"description": …}`, le pack.mcmeta de Minecraft), qui porte des fonctions et leurs etiquettes
//! (`fonctions/<espace>/…`, comme le dossier `fonctions/` du monde). Il s'appelle `paquet/<nom>` (« file/<nom> »
//! chez Minecraft) ; `epicube`, le jeu lui-meme, est toujours actif et toujours le premier (le pack « vanilla ») ;
//! `monde` est le dossier `fonctions/` du monde.
//!
//! Les paquets actifs sont ranges du moins prioritaire au plus prioritaire : une fonction se prend dans le dernier
//! qui l'a ; les etiquettes reunissent les valeurs de tous (`"replace": true` efface celles d'avant). Les paquets
//! trouves pour la premiere fois s'activent ; l'ordre et ceux que l'on a desactives se gardent dans `paquets.txt`.
//! Activer, desactiver ou `/recharger` relit fonctions et etiquettes et relance `#minecraft:load`.
use super::*;
use serde_json::Value;
use shared::commands as cmd;
use std::path::PathBuf;

/// Le paquet du jeu, requis.
pub const BUILTIN: &str = "epicube";
/// Le dossier `fonctions/` du monde.
pub const WORLD: &str = "monde";
const FILE: &str = "paquets.txt";

/// Les paquets actifs (dans l'ordre) et ceux que l'on a desactives.
#[derive(Clone, Debug, Default)]
pub struct Packs {
    pub enabled: Vec<String>,
    pub disabled: Vec<String>,
    pub scanned: bool,
}

/// Un nom de paquet a creer : lettres minuscules, chiffres, `_`, `-` et `.`.
pub fn valid_id(id: &str) -> bool {
    !id.is_empty() && id.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '_' | '-' | '.'))
}

/// La place ou ranger un paquet active : en dernier (le plus prioritaire), en premier (juste apres les paquets
/// fixes), avant ou apres un autre.
pub fn place(enabled: &[String], how: &[&str]) -> Result<usize, String> {
    let fixed = enabled.iter().take_while(|p| *p == BUILTIN).count();
    match how.first().map(|w| cmd::plain(w)).as_deref() {
        None | Some("dernier" | "last") => Ok(enabled.len()),
        Some("premier" | "first") => Ok(fixed),
        Some(w @ ("avant" | "before" | "apres" | "after")) => {
            let other = how.get(1).ok_or("Il manque le paquet de référence")?;
            let k = enabled.iter().position(|p| p == other).ok_or_else(|| format!("Paquet de données inconnu : « {other} »"))?;
            Ok(if matches!(w, "avant" | "before") { k.max(fixed) } else { k + 1 })
        }
        Some(other) => Err(format!("Place inconnue : {other} (premier, dernier, avant <paquet>, apres <paquet>)")),
    }
}

impl Server {
    fn packs_root(&self) -> Option<PathBuf> {
        self.world.dir.as_ref().map(|d| d.join("paquets"))
    }

    /// Le dossier des fonctions d'un paquet.
    fn pack_dir(&self, name: &str) -> Option<PathBuf> {
        if name == WORLD {
            return self.world.dir.as_ref().map(|d| d.join("fonctions"));
        }
        let n = name.strip_prefix("paquet/")?;
        self.packs_root().map(|r| r.join(n).join("fonctions"))
    }

    /// Tous les paquets connus : le jeu, le monde, puis ceux de `paquets/`, par nom.
    pub(crate) fn available_packs(&self) -> Vec<String> {
        let mut found: Vec<String> = self.packs_root().and_then(|r| std::fs::read_dir(r).ok()).map(|rd| rd.flatten().filter(|e| e.path().is_dir()).filter_map(|e| e.file_name().to_str().map(|n| format!("paquet/{n}"))).collect()).unwrap_or_default();
        found.sort();
        [BUILTIN.to_string(), WORLD.to_string()].into_iter().chain(found).collect()
    }

    /// La description d'un paquet (son `paquet.json`).
    fn pack_description(&self, name: &str) -> String {
        match name {
            BUILTIN => "Les données d'Epicube".into(),
            WORLD => "Les fonctions du monde".into(),
            _ => name
                .strip_prefix("paquet/")
                .and_then(|n| self.packs_root().and_then(|r| std::fs::read_to_string(r.join(n).join("paquet.json")).ok()))
                .and_then(|t| serde_json::from_str::<Value>(&t).ok())
                .and_then(|v| v.get("description").or_else(|| v.get("pack").and_then(|p| p.get("description"))).map(shared::aventure::text_line))
                .unwrap_or_default(),
        }
    }

    /// Relit les paquets (au premier besoin, et a `/recharger`) : ceux qui ont disparu s'en vont, les nouveaux
    /// s'activent, le jeu reste le premier.
    pub(crate) fn packs_scan(&mut self) {
        if self.packs.scanned {
            return;
        }
        self.packs.scanned = true;
        let all = self.available_packs();
        let saved = self.world.dir.as_ref().and_then(|d| std::fs::read_to_string(d.join(FILE)).ok()).unwrap_or_default();
        let (mut on, mut off) = (Vec::new(), Vec::new());
        for l in saved.lines().map(str::trim) {
            match l.split_at_checked(1) {
                Some(("+", n)) if all.iter().any(|a| a == n) && !on.iter().any(|x| x == n) => on.push(n.to_string()),
                Some(("-", n)) if all.iter().any(|a| a == n) => off.push(n.to_string()),
                _ => {}
            }
        }
        for p in &all {
            if !on.contains(p) && !off.contains(p) {
                on.push(p.clone());
            }
        }
        on.retain(|p| p != BUILTIN);
        off.retain(|p| p != BUILTIN);
        on.insert(0, BUILTIN.to_string());
        (self.packs.enabled, self.packs.disabled) = (on, off);
    }

    fn packs_save(&self) {
        let Some(d) = self.world.dir.as_ref() else { return };
        let body: String = self.packs.enabled.iter().map(|p| format!("+{p}\n")).chain(self.packs.disabled.iter().map(|p| format!("-{p}\n"))).collect();
        if let Err(e) = disque::ecrire_en_gardant(&d.join(FILE), body.as_bytes()) {
            eprintln!("Echec de la sauvegarde des paquets : {e}");
        }
    }

    /// Les dossiers de fonctions des paquets actifs, du moins prioritaire au plus prioritaire.
    pub(crate) fn function_dirs(&mut self) -> Vec<PathBuf> {
        self.packs_scan();
        self.packs.enabled.clone().iter().filter_map(|p| self.pack_dir(p)).collect()
    }

    /// Les fonctions et leurs etiquettes se relisent ; `#minecraft:load` repart (MinecraftServer.reloadResources).
    pub(crate) fn packs_reload(&mut self) {
        self.fonctions.clear();
        self.fonction_tags.clear();
        self.fonction_tags_absentes.clear();
        self.fn_loaded = false;
    }

    /// /paquet liste [disponibles|actifs] | activer <paquet> [premier|dernier|avant|apres <paquet>] |
    /// desactiver <paquet> | creer <nom> <description>
    pub(crate) fn cmd_datapack(&mut self, args: &[&str]) -> Result<String, String> {
        let usage = "/paquet liste [disponibles|actifs] | activer <paquet> [premier|dernier|avant <paquet>|apres <paquet>] | desactiver <paquet> | creer <nom> <description>";
        self.packs_scan();
        let link = |srv: &Server, p: &str| shared::texte::event(shared::texte::EV_HOVER, &srv.pack_description(p), &format!("[{p}]"));
        match cmd::plain(args.first().ok_or(usage)?).as_str() {
            "liste" | "list" => {
                let on: Vec<String> = self.packs.enabled.iter().map(|p| link(self, p)).collect();
                let avail: Vec<String> = self.available_packs().into_iter().filter(|p| !self.packs.enabled.contains(p)).collect();
                let avail_line = if avail.is_empty() {
                    "Il n'y a plus de paquets de données disponibles".to_string()
                } else {
                    format!("Il y a {} paquet(s) de données disponible(s) : {}", avail.len(), avail.iter().map(|p| link(self, p)).collect::<Vec<_>>().join(", "))
                };
                let on_line = format!("Il y a {} paquet(s) de données actif(s) : {}", on.len(), on.join(", "));
                match args.get(1).map(|w| cmd::plain(w)).as_deref() {
                    None => Ok(format!("{on_line}\n{avail_line}")),
                    Some("disponibles" | "available") => Ok(avail_line),
                    Some("actifs" | "enabled") => Ok(on_line),
                    Some(other) => Err(format!("Liste inconnue : {other} (disponibles, actifs)")),
                }
            }
            "activer" | "enable" => {
                let name = *args.get(1).ok_or(usage)?;
                if !self.available_packs().iter().any(|p| p == name) {
                    return Err(format!("Paquet de données inconnu : « {name} »"));
                }
                if self.packs.enabled.iter().any(|p| p == name) {
                    return Err(format!("Le paquet « {name} » est déjà actif !"));
                }
                let k = place(&self.packs.enabled, &args[2..])?;
                self.packs.enabled.insert(k, name.to_string());
                self.packs.disabled.retain(|p| p != name);
                self.packs_save();
                self.packs_reload();
                Ok(format!("Activation du paquet de données {}\nRechargement !", link(self, name)))
            }
            "desactiver" | "disable" => {
                let name = *args.get(1).ok_or(usage)?;
                if name == BUILTIN {
                    return Err(format!("Le paquet « {BUILTIN} » est requis"));
                }
                let Some(k) = self.packs.enabled.iter().position(|p| p == name) else { return Err(format!("Le paquet « {name} » n'est pas actif !")) };
                self.packs.enabled.remove(k);
                self.packs.disabled.push(name.to_string());
                self.packs_save();
                self.packs_reload();
                Ok(format!("Désactivation du paquet de données {}\nRechargement !", link(self, name)))
            }
            "creer" | "create" => {
                let id = *args.get(1).ok_or(usage)?;
                let description = args.get(2..).map(|d| d.join(" ")).filter(|d| !d.is_empty()).ok_or(usage)?;
                if !valid_id(id) {
                    return Err(format!("Caractères interdits dans le nom du paquet « {id} »"));
                }
                let root = self.packs_root().ok_or("Ce monde n'est pas sauvegardé : pas de dossier où créer un paquet")?;
                let dir = root.join(id);
                if dir.exists() {
                    return Err(format!("Un paquet nommé « {id} » existe déjà"));
                }
                std::fs::create_dir_all(dir.join("fonctions")).map_err(|e| format!("Impossible de créer le paquet : {e}"))?;
                let meta = serde_json::json!({"description": description});
                std::fs::write(dir.join("paquet.json"), serde_json::to_string_pretty(&meta).unwrap_or_default()).map_err(|e| format!("Impossible de créer le paquet : {e}"))?;
                Ok(format!("Paquet « paquet/{id} » créé"))
            }
            other => Err(format!("Action inconnue : {other} ({usage})")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn places_like_minecraft() {
        let on: Vec<String> = ["epicube", "monde", "paquet/a"].map(String::from).to_vec();
        assert_eq!(place(&on, &[]), Ok(3));
        assert_eq!(place(&on, &["premier"]), Ok(1));
        assert_eq!(place(&on, &["avant", "epicube"]), Ok(1));
        assert_eq!(place(&on, &["apres", "monde"]), Ok(2));
        assert!(place(&on, &["avant", "paquet/z"]).is_err());
        assert!(valid_id("mon_paquet-2.0") && !valid_id("Mon Paquet") && !valid_id(""));
    }

    /// Les paquets d'un monde : trouves et actives, leurs fonctions et etiquettes par priorite, desactives,
    /// reordonnes, crees ; l'ordre garde.
    #[test]
    fn datapacks_like_minecraft() {
        let dir = std::env::temp_dir().join(format!("epicube-paquets-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let w = |p: &str, t: &str| {
            let f = dir.join(p);
            std::fs::create_dir_all(f.parent().unwrap()).unwrap();
            std::fs::write(f, t).unwrap();
        };
        w("fonctions/epicube/f.mcfunction", "say monde");
        w("paquets/a/paquet.json", r#"{"description":"Le paquet A"}"#);
        w("paquets/a/fonctions/epicube/f.mcfunction", "say a");
        w("paquets/a/fonctions/minecraft/tags/load.json", r#"{"values":["epicube:f"]}"#);
        w("paquets/b/fonctions/epicube/f.mcfunction", "say b");
        w("paquets/b/fonctions/minecraft/tags/load.json", r#"{"values":["epicube:g"]}"#);
        let mut srv = Server::new(64, None);
        srv.world.dir = Some(dir.clone());
        let r = srv.cmd_datapack(&["liste"]).unwrap();
        assert!(shared::texte::strip(&r).starts_with("Il y a 4 paquet(s) de données actif(s) : [epicube], [monde], [paquet/a], [paquet/b]"), "{r}");
        assert!(r.contains("Il n'y a plus de paquets de données disponibles"));
        assert!(shared::texte::events(&r).iter().any(|e| e.3 == "Le paquet A"));
        // Le dernier actif l'emporte ; les etiquettes se reunissent.
        assert_eq!(srv.fonction_lines("epicube:f"), Some(vec!["say b".to_string()]));
        assert_eq!(srv.fonction_tag("minecraft:load"), Some(vec!["epicube:f".to_string(), "epicube:g".to_string()]));
        // Desactive : le suivant reprend ; deja inactif, une erreur.
        assert!(srv.cmd_datapack(&["desactiver", "paquet/b"]).unwrap().contains("Rechargement"));
        assert_eq!(srv.fonction_lines("epicube:f"), Some(vec!["say a".to_string()]));
        assert!(srv.cmd_datapack(&["desactiver", "paquet/b"]).is_err());
        assert!(srv.cmd_datapack(&["desactiver", "epicube"]).is_err());
        assert!(srv.cmd_datapack(&["liste", "disponibles"]).unwrap().contains("Il y a 1 paquet(s) de données disponible(s)"));
        // Active en premier : le monde l'emporte alors.
        srv.cmd_datapack(&["desactiver", "paquet/a"]).unwrap();
        srv.cmd_datapack(&["activer", "paquet/a", "premier"]).unwrap();
        assert_eq!(srv.packs.enabled, vec!["epicube", "paquet/a", "monde"]);
        assert_eq!(srv.fonction_lines("epicube:f"), Some(vec!["say monde".to_string()]));
        assert!(srv.cmd_datapack(&["activer", "paquet/a"]).is_err());
        assert!(srv.cmd_datapack(&["activer", "paquet/zz"]).is_err());
        srv.cmd_datapack(&["activer", "paquet/b", "avant", "monde"]).unwrap();
        assert_eq!(srv.packs.enabled, vec!["epicube", "paquet/a", "paquet/b", "monde"]);
        // L'ordre se garde.
        let mut again = Server::new(64, None);
        again.world.dir = Some(dir.clone());
        again.packs_scan();
        assert_eq!(again.packs.enabled, srv.packs.enabled);
        // Creer : un nom permis, pas deux fois ; le nouveau est disponible.
        assert!(srv.cmd_datapack(&["creer", "Mauvais Nom", "x"]).is_err());
        srv.cmd_datapack(&["creer", "neuf", "Un", "paquet", "neuf"]).unwrap();
        assert!(srv.cmd_datapack(&["creer", "neuf", "encore"]).is_err());
        assert!(srv.available_packs().contains(&"paquet/neuf".to_string()));
        assert_eq!(srv.pack_description("paquet/neuf"), "Un paquet neuf");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
