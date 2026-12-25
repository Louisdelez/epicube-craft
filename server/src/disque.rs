//! Ecriture et lecture sures des sauvegardes.
//!
//! Un fichier n'est jamais reecrit sur place : la nouvelle version est ecrite a cote (`.tmp`), forcee sur
//! le disque, puis mise a la place de l'ancienne d'un seul geste (renommage). Un arret brutal laisse donc
//! soit l'ancienne version, soit la nouvelle, jamais un melange des deux.
//!
//! Les petits fichiers precieux (le monde, les joueurs, les numeros des blocs de mods) gardent aussi leur
//! version precedente (`.prec`). Un fichier illisible n'est jamais efface ni ecrase : il est mis de cote
//! (`.illisible`) et l'on reprend la version precedente quand elle existe.
use std::collections::HashMap;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex, OnceLock};

/// Les ecritures confiees au fil d'ecriture (`ecrire_chunk_plus_tard`), pas encore sur le disque : la derniere
/// version de chaque fichier. `lire` les voit avant le disque.
struct EnAttente {
    fichiers: Mutex<HashMap<PathBuf, Arc<Contenu>>>,
    vide: Condvar,
}

/// Ce qu'un fichier en attente contiendra : des octets, ou un chunk que le fil d'ecriture encodera lui-meme (n° 138 :
/// l'encodage hors du fil du jeu ; la copie d'un chunk partage ses tranches, elle ne coute presque rien).
enum Contenu {
    Octets(Arc<Vec<u8>>),
    Chunk(shared::chunk::Chunk),
}

impl Contenu {
    fn octets(&self) -> std::borrow::Cow<'_, [u8]> {
        match self {
            Contenu::Octets(d) => std::borrow::Cow::Borrowed(d),
            Contenu::Chunk(c) => std::borrow::Cow::Owned(c.encode()),
        }
    }
}

fn en_attente() -> &'static EnAttente {
    static ATTENTE: OnceLock<EnAttente> = OnceLock::new();
    ATTENTE.get_or_init(|| EnAttente { fichiers: Mutex::new(HashMap::new()), vide: Condvar::new() })
}

/// Comment le fil d'ecriture ecrit un fichier.
#[derive(Clone, Copy, PartialEq)]
enum Facon {
    /// Un chunk : compresse.
    Compresse,
    /// Tel quel, en gardant la version en place sous `.prec` (`ecrire_en_gardant`).
    EnGardant,
    /// Le journal d'un ensemble de fichiers (`fin_ensemble`), puis sa fin : tout est ecrit, il s'efface.
    Journal,
    FinJournal,
}

/// Les fichiers a ecrire, dans l'ordre, et si une ecriture est en cours (une seule a la fois).
fn voie() -> &'static Mutex<(std::collections::VecDeque<(PathBuf, Facon)>, bool)> {
    static VOIE: OnceLock<Mutex<(std::collections::VecDeque<(PathBuf, Facon)>, bool)>> = OnceLock::new();
    VOIE.get_or_init(Default::default)
}

/// L'ecriture : chaque fichier confie, dans l'ordre, la derniere version seulement. Avec chaque fichier : faut-il le
/// compresser (les chunks, n° 138 de l'audit Horizon) ? L'encodage et la compression se font ici, pas dans le fil du
/// jeu. Elle
/// tourne sur un fil a elle, un fichier apres l'autre, tant qu'il en reste : elle attend surtout le disque
/// (`sync_all`), jusqu'a vingt secondes par sauvegarde sur un disque externe. Dans la reserve commune
/// (`shared::fils`), elle tenait le fil que le terrain lointain laisse libre : plus rien ne se maillait, et un bloc pose
/// restait invisible tout ce temps.
fn ecrire_la_file() {
    let attente = en_attente();
    loop {
        let item = {
            let mut v = voie().lock().unwrap_or_else(|e| e.into_inner());
            let item = v.0.pop_front();
            if item.is_none() {
                v.1 = false;
            }
            item
        };
        let Some((path, z)) = item else { return };
        let Some(data) = attente.fichiers.lock().unwrap_or_else(|e| e.into_inner()).get(&path).cloned() else { continue };
        let octets = data.octets();
        let ecrit = match z {
            Facon::Compresse => ecrire(&path, &shared::chunk::wire(&octets)),
            Facon::EnGardant => ecrire_en_gardant(&path, &octets),
            Facon::Journal => ecrire_vraiment(&path, &octets),
            Facon::FinJournal => fs::remove_file(path.with_extension(JOURNAL)),
        };
        if let Err(e) = ecrit {
            eprintln!("Echec de l'ecriture de {} : {e}", path.display());
        }
        let mut fichiers = attente.fichiers.lock().unwrap_or_else(|e| e.into_inner());
        // Une version plus recente a pu arriver entre-temps : elle reste, et sera ecrite a son tour.
        if fichiers.get(&path).is_some_and(|d| Arc::ptr_eq(d, &data)) {
            fichiers.remove(&path);
        }
        if fichiers.is_empty() {
            attente.vide.notify_all();
        }
    }
}

/// Confie `data` au fil d'ecriture : le jeu n'attend pas le disque. Meme surete que `ecrire` ; `lire` voit
/// la nouvelle version tout de suite, et `attendre` la sait sur le disque. `data` est un chunk encode : le fil
/// d'ecriture le compresse (`Chunk::decode` lit les deux formes).
pub fn ecrire_chunk_plus_tard(path: PathBuf, data: Arc<Vec<u8>>) {
    confier(path, Contenu::Octets(data), Facon::Compresse);
}

/// Comme `ecrire_chunk_plus_tard`, avec le chunk lui-meme (une copie) : le fil d'ecriture l'encode.
pub fn ecrire_chunk_copie_plus_tard(path: PathBuf, c: shared::chunk::Chunk) {
    confier(path, Contenu::Chunk(c), Facon::Compresse);
}

/// n° 120 de l'audit Horizon : `ecrire_en_gardant` sur le fil d'ecriture. Le jeu n'attend plus que le disque ait
/// copie l'ancienne version et force la nouvelle (le monde et ses creatures : 200 ms d'un tick a chaque
/// sauvegarde). A ne lire qu'avec `lire` ou `lire_seulement`, qui voient la version en attente.
pub fn ecrire_en_gardant_plus_tard(path: PathBuf, data: Vec<u8>) {
    let reste = ENSEMBLE.with_borrow_mut(|e| match e {
        Some(v) => {
            v.push((path.clone(), data));
            None
        }
        None => Some(data),
    });
    let Some(data) = reste else { return };
    confier(path, Contenu::Octets(Arc::new(data)), Facon::EnGardant);
}

/// Ce que porte le nom du journal d'un ensemble.
const JOURNAL: &str = "journal";

thread_local! {
    /// Entre `debut_ensemble` et `fin_ensemble` : les fichiers precieux confies par ce fil.
    static ENSEMBLE: std::cell::RefCell<Option<Vec<(PathBuf, Vec<u8>)>>> = const { std::cell::RefCell::new(None) };
}

/// Ce que `ecrire_en_gardant_plus_tard` recevra jusqu'a `fin_ensemble` ira sur le disque d'un seul bloc : tout, ou
/// rien. Une bete qui passe d'un monde a l'autre change deux fichiers : sans cela, un arret entre les deux la perdrait,
/// ou la doublerait.
pub fn debut_ensemble() {
    ENSEMBLE.with_borrow_mut(|e| {
        e.get_or_insert_default();
    });
}

/// Confie l'ensemble au fil d'ecriture. Tout s'ecrit d'abord dans un journal, pose d'un seul geste dans `dir` ; puis
/// chaque fichier a sa place ; puis le journal s'efface. Un arret en chemin, et `reprendre` finit le travail.
pub fn fin_ensemble(dir: &Path) {
    let fichiers = ENSEMBLE.with_borrow_mut(Option::take).unwrap_or_default();
    static NUMERO: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
    let contenu: Option<Vec<(Vec<String>, &[u8])>> = fichiers.iter().map(|(p, d)| Some((noms(p.strip_prefix(dir).ok()?)?, d.as_slice()))).collect();
    let journal = contenu.filter(|c| c.len() > 1).and_then(|c| bincode::serialize(&c).ok());
    // Deux ensembles ne se melangent pas : chacun a son journal, et le premier est efface avant que le second naisse.
    let nom = dir.join(format!("passage-{}", NUMERO.fetch_add(1, std::sync::atomic::Ordering::Relaxed)));
    let pose = journal.is_some();
    if let Some(j) = journal {
        confier(nom.with_extension(JOURNAL), Contenu::Octets(Arc::new(j)), Facon::Journal);
    }
    for (p, d) in fichiers {
        confier(p, Contenu::Octets(Arc::new(d)), Facon::EnGardant);
    }
    if pose {
        confier(nom.with_extension("fin"), Contenu::Octets(Arc::default()), Facon::FinJournal);
    }
}

/// Les dossiers et le nom d'un chemin ordinaire, sans racine ni retour en arriere.
fn noms(p: &Path) -> Option<Vec<String>> {
    p.components().map(|c| match c {
        std::path::Component::Normal(n) => n.to_str().map(str::to_string),
        _ => None,
    }).collect()
}

/// A l'ouverture d'une partie, avant d'en lire quoi que ce soit : si l'ecriture d'un ensemble a ete coupee, la finir.
pub fn reprendre(dir: &Path) {
    // Une partie que l'on rouvre aussitot ecrit peut-etre encore : ses ecritures d'abord.
    while en_attente().fichiers.lock().unwrap_or_else(|e| e.into_inner()).keys().any(|p| p.starts_with(dir)) {
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    let Ok(liste) = fs::read_dir(dir) else { return };
    let mut journaux: Vec<PathBuf> = liste.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == JOURNAL)).collect();
    journaux.sort();
    for j in journaux {
        let lu = fs::read(&j).ok().and_then(|d| bincode::deserialize::<Vec<(Vec<String>, Vec<u8>)>>(&d).ok());
        // Une partie peut venir d'ailleurs : son journal n'ecrit que dans son dossier.
        let sains = lu.filter(|l| l.iter().all(|(n, _)| !n.is_empty() && noms(&n.iter().collect::<PathBuf>()).as_ref() == Some(n)));
        let Some(fichiers) = sains else {
            mettre_de_cote(&j);
            continue;
        };
        let mut fini = true;
        for (n, d) in fichiers {
            let cible = n.iter().fold(dir.to_path_buf(), |p, n| p.join(n));
            if let Some(parent) = cible.parent() {
                let _ = fs::create_dir_all(parent);
            }
            if let Err(e) = ecrire_en_gardant(&cible, &d) {
                eprintln!("Echec de la reprise de {} : {e}", cible.display());
                fini = false;
            }
        }
        if fini {
            eprintln!("Sauvegarde interrompue : terminee avec {}", j.display());
            let _ = fs::remove_file(&j);
        }
    }
}

fn confier(path: PathBuf, data: Contenu, z: Facon) {
    en_attente().fichiers.lock().unwrap_or_else(|e| e.into_inner()).insert(path.clone(), Arc::new(data));
    let lancer = {
        let mut v = voie().lock().unwrap_or_else(|e| e.into_inner());
        v.0.push_back((path, z));
        !std::mem::replace(&mut v.1, true)
    };
    // Sans fils (le web), on ecrit tout de suite.
    if lancer {
        let fil = std::thread::Builder::new().name("sauvegarde".into()).spawn(|| {
            shared::fils::priorite_basse();
            ecrire_la_file();
        });
        if fil.is_err() {
            ecrire_la_file();
        }
    }
}

/// Les octets de `path` tels que `lire` les verrait (la version confiee au fil d'ecriture d'abord), sans rien
/// mettre de cote : pour un simple coup d'oeil (n° 46, l'anneau lointain), un fichier illisible reste a sa place.
pub fn lire_seulement(path: &Path) -> Option<Vec<u8>> {
    let attente = en_attente().fichiers.lock().unwrap_or_else(|e| e.into_inner()).get(path).cloned();
    match attente {
        Some(d) => Some(d.octets().into_owned()),
        None => fs::read(path).ok(),
    }
}

/// Le fichier existe, sur le disque ou confie au fil d'ecriture.
pub fn existe(path: &Path) -> bool {
    en_attente().fichiers.lock().unwrap_or_else(|e| e.into_inner()).contains_key(path) || path.exists()
}

/// Attend que tout ce qui a ete confie au fil d'ecriture soit sur le disque (avant d'arreter le jeu).
pub fn attendre() {
    let attente = en_attente();
    let mut fichiers = attente.fichiers.lock().unwrap_or_else(|e| e.into_inner());
    while !fichiers.is_empty() {
        fichiers = attente.vide.wait_timeout(fichiers, std::time::Duration::from_millis(200)).unwrap_or_else(|e| e.into_inner()).0;
    }
}

/// L'empreinte du dernier contenu ecrit dans chaque fichier : un fichier inchange n'est pas reecrit (ni force
/// sur le disque) a chaque sauvegarde.
fn ecrits() -> &'static Mutex<HashMap<PathBuf, u64>> {
    static ECRITS: OnceLock<Mutex<HashMap<PathBuf, u64>>> = OnceLock::new();
    ECRITS.get_or_init(Default::default)
}

fn empreinte(data: &[u8]) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    data.hash(&mut h);
    h.finish()
}

/// Ce contenu est deja celui du fichier sur le disque.
fn deja_ecrit(path: &Path, h: u64) -> bool {
    ecrits().lock().unwrap_or_else(|e| e.into_inner()).get(path) == Some(&h) && path.exists()
}

/// `fichier.bin` -> `fichier.bin.<fin>`, dans le meme dossier.
fn voisin(path: &Path, fin: &str) -> PathBuf {
    let mut nom = path.file_name().map(|n| n.to_os_string()).unwrap_or_default();
    nom.push(".");
    nom.push(fin);
    path.with_file_name(nom)
}

/// Ecrit `data` dans `path` sans jamais laisser un fichier a moitie ecrit.
pub fn ecrire(path: &Path, data: &[u8]) -> io::Result<()> {
    let h = empreinte(data);
    if deja_ecrit(path, h) {
        return Ok(());
    }
    ecrire_vraiment(path, data)?;
    ecrits().lock().unwrap_or_else(|e| e.into_inner()).insert(path.to_path_buf(), h);
    Ok(())
}

fn ecrire_vraiment(path: &Path, data: &[u8]) -> io::Result<()> {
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
    if deja_ecrit(path, empreinte(data)) {
        return Ok(());
    }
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
    // Une version confiee au fil d'ecriture, pas encore sur le disque, est la bonne.
    let attente = en_attente().fichiers.lock().unwrap_or_else(|e| e.into_inner()).get(path).cloned();
    if let Some(v) = attente.and_then(|d| decoder(&d.octets())) {
        return Lu::Bon(v);
    }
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
        ecrits().lock().unwrap_or_else(|e| e.into_inner()).remove(path);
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

    /// La sauvegarde ne prend pas un fil de la reserve, et n'en attend pas : meme tous pris, elle s'ecrit.
    #[test]
    fn la_sauvegarde_a_son_fil() {
        let d = dossier("fil");
        let (lacher, attendre_ici) = std::sync::mpsc::channel::<()>();
        let porte = Arc::new(Mutex::new(attendre_ici));
        for _ in 0..shared::fils::reserve_fils() {
            let porte = porte.clone();
            // Un seul tient la porte, les autres attendent son verrou : tous sont pris jusqu'a ce qu'on lache.
            shared::fils::confier_devant(shared::fils::Urgence::Urgent, move || drop(porte.lock().unwrap_or_else(|e| e.into_inner()).recv()));
        }
        let f = d.join("chunk.bin");
        ecrire_en_gardant_plus_tard(f.clone(), b"ok : ecrit".to_vec());
        let debut = std::time::Instant::now();
        while !f.exists() && debut.elapsed().as_secs() < 20 {
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        let ecrit = f.exists();
        drop(lacher);
        assert!(ecrit, "la sauvegarde attend un fil de la reserve");
        let _ = fs::remove_dir_all(&d);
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
    fn ecrire_en_gardant_plus_tard_se_lit_tout_de_suite_et_garde_la_precedente() {
        let d = dossier("plus-tard");
        let f = d.join("monde.bin");
        ecrire_en_gardant(&f, b"ok ancien").unwrap();
        ecrire_en_gardant_plus_tard(f.clone(), b"ok recent".to_vec());
        assert_eq!(lire(&f, texte).ok().as_deref(), Some("ok recent"));
        attendre();
        assert_eq!(fs::read(&f).unwrap(), b"ok recent");
        assert_eq!(fs::read(voisin(&f, "prec")).unwrap(), b"ok ancien");
        let _ = fs::remove_dir_all(&d);
    }

    /// Le journal d'un ensemble coupe en route remet chaque fichier a sa version, et s'efface ; celui qui vise hors de
    /// la partie est mis de cote sans rien ecrire.
    #[test]
    fn un_ensemble_coupe_en_route_se_termine() {
        let d = dossier("ensemble");
        ecrire(&d.join("monde.bin"), b"ok vache ici").unwrap();
        ecrire(&d.join("monde_d4.bin"), b"ok rien").unwrap();
        debut_ensemble();
        ecrire_en_gardant_plus_tard(d.join("monde.bin"), b"ok rien".to_vec());
        ecrire_en_gardant_plus_tard(d.join("monde_d4.bin"), b"ok vache la-bas".to_vec());
        assert_eq!(fs::read(d.join("monde.bin")).unwrap(), b"ok vache ici", "rien ne s'ecrit avant la fin de l'ensemble");
        fin_ensemble(&d);
        attendre();
        assert_eq!(fs::read(d.join("monde.bin")).unwrap(), b"ok rien");
        assert_eq!(fs::read(d.join("monde_d4.bin")).unwrap(), b"ok vache la-bas");
        assert!(!fs::read_dir(&d).unwrap().flatten().any(|e| e.path().extension().is_some_and(|x| x == JOURNAL)), "le journal s'efface");
        // Coupe apres le premier fichier.
        let j = |l: &[(&[&str], &[u8])]| bincode::serialize(&l.iter().map(|(n, d)| (n.iter().map(|s| s.to_string()).collect::<Vec<_>>(), d.to_vec())).collect::<Vec<_>>()).unwrap();
        fs::write(d.join("passage-7.journal"), j(&[(&["monde.bin"], b"ok vache ici"), (&["monde_d4.bin"], b"ok rien"), (&["joueurs", "a.bin"], b"ok a")])).unwrap();
        fs::write(d.join("monde.bin"), b"ok vache ici").unwrap();
        reprendre(&d);
        assert_eq!(fs::read(d.join("monde.bin")).unwrap(), b"ok vache ici");
        assert_eq!(fs::read(d.join("monde_d4.bin")).unwrap(), b"ok rien");
        assert_eq!(fs::read(d.join("joueurs/a.bin")).unwrap(), b"ok a");
        assert!(!d.join("passage-7.journal").exists());
        fs::write(d.join("passage-8.journal"), j(&[(&["..", "dehors.bin"], b"ok"), (&["monde.bin"], b"ok faux")])).unwrap();
        reprendre(&d);
        assert_eq!(fs::read(d.join("monde.bin")).unwrap(), b"ok vache ici");
        assert!(!d.parent().unwrap().join("dehors.bin").exists());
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

    /// n° 138 : un chunk confie en copie est encode par le fil d'ecriture ; `lire` le voit avant, le disque apres.
    #[test]
    fn un_chunk_confie_en_copie_se_relit_pareil() {
        let d = PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../target/essais-disque-copie"));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        let f = d.join("c_3_4.bin");
        let mut c = shared::gen::generate(0, shared::gen::Seed::current(7), 3, 4);
        c.set(1, 200, 2, shared::blocks::GOLD_BLOCK);
        let attendu = c.encode();
        ecrire_chunk_copie_plus_tard(f.clone(), c.clone());
        let relu = |d: &[u8]| shared::chunk::Chunk::decode(d).map(|c| c.encode());
        assert_eq!(lire(&f, relu).ok().as_deref(), Some(attendu.as_slice()));
        attendre();
        assert!(shared::chunk::is_wire(&fs::read(&f).unwrap()), "compresse sur le disque");
        assert_eq!(lire(&f, relu).ok().as_deref(), Some(attendu.as_slice()));
        let _ = fs::remove_dir_all(&d);
    }
}
