// planete-prep verifie : dit ce qui existe et ce qui manque. N'ecrit rien, nulle part.

use crate::jeux;
use crate::{octets, Dossiers};
use std::path::Path;

/// Place libre sur le volume qui porte ce chemin, en octets.
pub fn place_libre(chemin: &Path) -> Option<u64> {
    use std::os::unix::ffi::OsStrExt;
    let c = std::ffi::CString::new(chemin.as_os_str().as_bytes()).ok()?;
    let mut s: libc::statvfs = unsafe { std::mem::zeroed() };
    // statvfs ne fait que lire l'etat du volume.
    let r = unsafe { libc::statvfs(c.as_ptr(), &mut s) };
    (r == 0).then(|| s.f_bavail as u64 * s.f_frsize as u64)
}

fn ligne_dossier(nom: &str, p: &Path) -> bool {
    let la = p.is_dir();
    println!("  {:<8} {:<52} {}", if la { "present" } else { "MANQUE" }, p.display(), nom);
    la
}

/// Les fichiers attendus d'un jeu (nom, taille), lus dans l'inventaire s'il existe.
fn attendus(inventaire: &Option<serde_json::Value>, id: &str) -> Option<Vec<(String, u64)>> {
    let jeu = inventaire.as_ref()?["jeux"].as_array()?.iter().find(|j| j["id"] == id)?;
    Some(
        jeu["fichiers"]
            .as_array()?
            .iter()
            .filter_map(|f| Some((f["nom"].as_str()?.to_string(), f["taille"].as_u64()?)))
            .collect(),
    )
}

pub fn lance(d: &Dossiers) -> Result<(), String> {
    println!("Racine des donnees (EPICUBE_PLANETE) : {}", d.racine.display());
    println!("Archive du brut (EPICUBE_PLANETE_ARCHIVE) : {}", d.archive.display());
    println!("\nDossiers :");
    let mut manque = 0;
    for (nom, p) in [
        ("racine", &d.racine),
        ("fichiers telecharges", &d.brut),
        ("recette convertie", &d.recette),
        ("horizon", &d.horizon),
        ("travail provisoire", &d.travail),
        ("copie de securite du brut", &d.archive_brut),
    ] {
        if !ligne_dossier(nom, p) {
            manque += 1;
        }
    }

    println!("\nPlace libre :");
    for (nom, p) in [("SSD (racine)", &d.racine), ("archive", &d.archive)] {
        match place_libre(p) {
            Some(n) => println!("  {:<14} {}", nom, octets(n)),
            None => println!("  {:<14} illisible ({})", nom, p.display()),
        }
    }

    let chemin_inv = d.racine.join("inventaire-v1.json");
    let inventaire: Option<serde_json::Value> =
        std::fs::read_to_string(&chemin_inv).ok().and_then(|t| serde_json::from_str(&t).ok());
    println!(
        "\nInventaire : {}",
        if inventaire.is_some() { chemin_inv.display().to_string() } else { "absent (planete-prep inventaire)".into() }
    );
    if let Some(inv) = &inventaire {
        if let (Some(t), Some(date)) = (inv["total_requis_octets"].as_u64(), inv["date"].as_str()) {
            println!("  total requis : {} (mesure le {date})", octets(t));
        }
    }

    println!("\nJeux dans brut/ :");
    let (mut complets, mut requis) = (0, 0);
    for jeu in jeux::tous() {
        if jeu.requis {
            requis += 1;
        }
        let dossier = d.brut.join(jeu.dossier);
        let etat = match attendus(&inventaire, jeu.id) {
            Some(liste) if !liste.is_empty() => {
                let bons = liste
                    .iter()
                    .filter(|(nom, taille)| {
                        std::fs::metadata(dossier.join(nom)).map(|m| m.len() == *taille).unwrap_or(false)
                    })
                    .count();
                if bons == liste.len() {
                    if jeu.requis {
                        complets += 1;
                    }
                    "complet".to_string()
                } else if bons == 0 {
                    "absent".to_string()
                } else {
                    format!("{bons} fichier(s) sur {}", liste.len())
                }
            }
            _ => {
                let n = std::fs::read_dir(&dossier).map(|r| r.count()).unwrap_or(0);
                if n == 0 {
                    "absent".to_string()
                } else {
                    format!("{n} fichier(s), sans inventaire pour verifier")
                }
            }
        };
        println!(
            "  {:<28} {:<10} {}",
            jeu.id,
            if jeu.requis { "requis" } else { "facultatif" },
            etat
        );
    }
    println!("\nBilan : {manque} dossier(s) manquant(s) ; {complets} jeu(x) requis complet(s) sur {requis}.");
    Ok(())
}
