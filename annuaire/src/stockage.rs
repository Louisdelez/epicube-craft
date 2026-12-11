//! Les fichiers de l'annuaire : du JSON (et les images des skins) dans le dossier de donnees. Chaque
//! ecriture passe par un fichier temporaire que l'on renomme ensuite : une coupure en pleine ecriture
//! laisse l'ancienne version intacte, jamais un fichier a moitie ecrit.
use serde::de::DeserializeOwned;
use serde::Serialize;
use std::io::Write;
use std::path::Path;

/// Ecrit `octets` dans `chemin` d'un seul coup : temporaire, vidage sur le disque, puis renommage.
pub fn ecrire(chemin: &Path, octets: &[u8]) -> std::io::Result<()> {
    let nom = chemin.file_name().and_then(|n| n.to_str()).unwrap_or("fichier");
    let temporaire = chemin.with_file_name(format!(".{nom}.{}.tmp", uuid::Uuid::new_v4().simple()));
    let resultat = (|| {
        let mut f = std::fs::File::create(&temporaire)?;
        f.write_all(octets)?;
        f.sync_all()?;
        std::fs::rename(&temporaire, chemin)
    })();
    if resultat.is_err() {
        let _ = std::fs::remove_file(&temporaire);
    }
    resultat
}

pub fn ecrire_json<T: Serialize>(chemin: &Path, valeur: &T) -> std::io::Result<()> {
    let octets = serde_json::to_vec(valeur).map_err(std::io::Error::other)?;
    ecrire(chemin, &octets)
}

/// Relit un fichier JSON ; absent, c'est la valeur par defaut. Illisible, on refuse de demarrer
/// plutot que de l'ecraser par une liste vide.
pub fn lire_json<T: DeserializeOwned + Default>(chemin: &Path) -> std::io::Result<T> {
    match std::fs::read(chemin) {
        Ok(octets) => serde_json::from_slice(&octets).map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, format!("{} illisible : {e}", chemin.display()))),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(T::default()),
        Err(e) => Err(e),
    }
}
