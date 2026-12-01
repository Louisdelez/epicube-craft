//! Ecriture et lecture sures des sauvegardes.
//!
//! Un fichier n'est jamais reecrit sur place : la nouvelle version est ecrite a cote (`.tmp`), forcee sur
//! le disque, puis mise a la place de l'ancienne d'un seul geste (renommage). Un arret brutal laisse donc
//! soit l'ancienne version, soit la nouvelle, jamais un melange des deux.
//!
//! Les petits fichiers precieux (le monde, les joueurs, les numeros des blocs de mods) gardent aussi leur
//! version precedente (`.prec`). Un fichier illisible n'est jamais efface ni ecrase : il est mis de cote
//! (`.illisible`) et l'on reprend la version precedente quand elle existe.
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

/// `fichier.bin` -> `fichier.bin.<fin>`, dans le meme dossier.
fn voisin(path: &Path, fin: &str) -> PathBuf {
    let mut nom = path.file_name().map(|n| n.to_os_string()).unwrap_or_default();
    nom.push(".");
    nom.push(fin);
    path.with_file_name(nom)
}

/// Ecrit `data` dans `path` sans jamais laisser un fichier a moitie ecrit.
pub fn ecrire(path: &Path, data: &[u8]) -> io::Result<()> {
    let tmp = voisin(path, "tmp");
    let essai = (|| {
        let mut f = fs::File::create(&tmp)?;
        f.write_all(data)?;
        f.sync_all()?;
        drop(f);
        fs::rename(&tmp, path)
    })();
    if essai.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    essai
}

/// Comme `ecrire`, en gardant d'abord la version en place sous `.prec`.
pub fn ecrire_en_gardant(path: &Path, data: &[u8]) -> io::Result<()> {
    if path.exists() {
        // La copie (et non un renommage) laisse toujours un fichier en place, meme pendant l'ecriture.
        let _ = fs::copy(path, voisin(path, "prec"));
    }
    ecrire(path, data)
}

/// Met de cote un fichier illisible, sans jamais en ecraser un autre deja mis de cote.
pub fn mettre_de_cote(path: &Path) -> Option<PathBuf> {
    let mut cible = voisin(path, "illisible");
    let mut n = 2;
    while cible.exists() {
        cible = voisin(path, &format!("illisible{n}"));
        n += 1;
    }
    match fs::rename(path, &cible) {
        Ok(()) => {
            eprintln!("Sauvegarde illisible : {} est mise de cote sous {}", path.display(), cible.display());
            Some(cible)
        }
        Err(e) => {
            eprintln!("Sauvegarde illisible : {} ({e})", path.display());
            None
        }
    }
}

/// Ce que donne la lecture d'une sauvegarde.
pub enum Lu<T> {
    /// Rien sur le disque : c'est un nouveau fichier.
    Absent,
    Bon(T),
    /// Le fichier etait la mais illisible, sans version precedente lisible : il a ete mis de cote.
    Perdu,
}

impl<T> Lu<T> {
    pub fn ok(self) -> Option<T> {
        match self {
            Lu::Bon(v) => Some(v),
            _ => None,
        }
    }
}

/// Lit `path` avec `decoder`. Un fichier illisible est mis de cote ; la version precedente (`.prec`) prend
/// alors sa place si elle se lit.
pub fn lire<T>(path: &Path, decoder: impl Fn(&[u8]) -> Option<T>) -> Lu<T> {
    let mut perdu = false;
    if path.exists() {
        if let Some(v) = fs::read(path).ok().and_then(|d| decoder(&d)) {
            return Lu::Bon(v);
        }
        perdu = mettre_de_cote(path).is_some() || path.exists();
    }
    let prec = voisin(path, "prec");
    if let Some(v) = fs::read(&prec).ok().and_then(|d| decoder(&d)) {
        eprintln!("Sauvegarde reprise de la version precedente : {}", prec.display());
        if fs::copy(&prec, path).is_err() {
            eprintln!("Impossible de remettre en place {}", path.display());
        }
        return Lu::Bon(v);
    }
    if perdu {
        Lu::Perdu
    } else {
        Lu::Absent
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dossier(nom: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("epicube-disque-{nom}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    fn texte(d: &[u8]) -> Option<String> {
        let t = String::from_utf8(d.to_vec()).ok()?;
        t.starts_with("ok").then_some(t)
    }

    #[test]
    fn ecriture_sans_reste_et_relecture() {
        let d = dossier("ecrire");
        let f = d.join("monde.bin");
        ecrire(&f, b"ok 1").unwrap();
        ecrire(&f, b"ok 2").unwrap();
        assert_eq!(fs::read(&f).unwrap(), b"ok 2");
        assert!(!voisin(&f, "tmp").exists(), "le fichier temporaire doit disparaitre");
        assert!(matches!(lire(&d.join("autre.bin"), texte), Lu::Absent));
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn un_fichier_abime_est_garde_et_la_version_precedente_reprise() {
        let d = dossier("abime");
        let f = d.join("joueur.bin");
        ecrire_en_gardant(&f, b"ok ancien").unwrap();
        ecrire_en_gardant(&f, b"ok recent").unwrap();
        assert_eq!(fs::read(voisin(&f, "prec")).unwrap(), b"ok ancien");
        // Le disque a abime le fichier : il est mis de cote, la version precedente le remplace.
        fs::write(&f, b"\0\0 casse").unwrap();
        assert_eq!(lire(&f, texte).ok().as_deref(), Some("ok ancien"));
        assert_eq!(fs::read(voisin(&f, "illisible")).unwrap(), b"\0\0 casse");
        assert_eq!(fs::read(&f).unwrap(), b"ok ancien");
        // Sans version precedente : le fichier est garde de cote, rien n'est efface.
        let g = d.join("c_0_0.bin");
        fs::write(&g, b"casse 1").unwrap();
        assert!(matches!(lire(&g, texte), Lu::Perdu));
        fs::write(&g, b"casse 2").unwrap();
        assert!(matches!(lire(&g, texte), Lu::Perdu));
        assert_eq!(fs::read(voisin(&g, "illisible")).unwrap(), b"casse 1");
        assert_eq!(fs::read(voisin(&g, "illisible2")).unwrap(), b"casse 2");
        assert!(!g.exists());
        let _ = fs::remove_dir_all(&d);
    }
}
