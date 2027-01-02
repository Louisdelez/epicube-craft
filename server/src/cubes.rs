//! Lots C3 et C6 du plan de la Terre : les mondes cubiques cote serveur.
//!
//! Un monde cubique (`shared::terre::cubique`) range toujours ses colonnes par (cx, cz), mais une colonne n'y tient que
//! les cubes charges, de n'importe quelle hauteur (`shared::cube`). Un cube arrive du disque ou de la generation, seul ;
//! il repart seul quand plus personne ne le regarde.
//!
//! La sauvegarde (C6) : une petite base cle -> valeur par monde (`<prefixe>cubes.base`), ou chaque cube change garde sa
//! **difference** avec ce que la generation aurait donne : la liste de ses cases changees, ou le cube entier s'il en a
//! beaucoup. Un cube redevenu celui de la generation (casse puis repose a l'identique) n'y pese plus rien. La base est
//! un journal : chaque ecriture s'ajoute a la fin, l'index se refait a l'ouverture, et le journal se recopie sans ses
//! vieilles versions quand elles y prennent plus de la moitie de la place.
use crate::world::{World, SChunk};
use shared::blocks;
use shared::cube::{self, Cube};
use shared::planete::source::Source;
use std::collections::{HashMap, HashSet};
use std::fs::{File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::{mpsc, Arc, Mutex, MutexGuard};

pub type Cle = [i32; 3];

/// La cle d'un cube a partir d'une case du monde.
pub fn cle_de(p: [i32; 3]) -> Cle {
    [p[0] >> 4, p[1].div_euclid(16), p[2] >> 4]
}

/// Un cube que la reserve a fini ; tout ce que le fil du jeu n'aura pas a calculer vient avec : ses octets pour le reseau
/// (sauf une copie, ou l'on recopiera ce que les joueurs ont change) et le toit de sa colonne tel que la Terre le genere.
struct Fini {
    k: Cle,
    cube: Cube,
    octets: Option<Arc<Vec<u8>>>,
    toit: Option<[i32; 256]>,
    /// Le pas de l'annee dont il montre la neige (voir `hiver`).
    neige: Option<usize>,
}

/// La difference d'un cube a sauver, calculee par la reserve : son numero (`Etat::a_ecrire`) dit si elle vaut encore.
type Ecrit = (Cle, u64, Option<Vec<u8>>);

/// L'etat des cubes d'un monde cubique (vide pour un pays).
pub struct Etat {
    /// Changes depuis leur derniere sauvegarde.
    pub changes: HashSet<Cle>,
    /// Leurs octets pour le reseau (`cube::emballer`), gardes tant qu'ils ne changent pas.
    pub emballes: rustc_hash::FxHashMap<Cle, Arc<Vec<u8>>>,
    /// Le temps passe a charger des cubes dans le fil du jeu, pendant ce tick (voir `vue_cubique`).
    pub sur_place: std::time::Duration,
    /// Demandes a la reserve de fils, et ce qu'elle a fini.
    pub demandes: HashSet<Cle>,
    retour: mpsc::Sender<Fini>,
    finis: Mutex<mpsc::Receiver<Fini>>,
    prets: rustc_hash::FxHashMap<Cle, (Cube, Option<Arc<Vec<u8>>>, Option<usize>)>,
    /// Les toits qu'elle a calcules, pour la premiere fois qu'on les demande.
    toits_prets: rustc_hash::FxHashMap<(i32, i32), [i32; 256]>,
    /// Les toits des colonnes : la plus haute case qui n'est pas de l'air (au-dessus, le plein ciel), par colonne.
    pub toits: rustc_hash::FxHashMap<(i32, i32), Arc<[i32; 256]>>,
    /// Les colonnes dont le toit a change, a renvoyer aux joueurs.
    pub toits_changes: HashSet<(i32, i32)>,
    /// La Terre, pres des coutures (voir `coutures`) : les cubes que voit un joueur ; ceux qu'un geste tient charges, et
    /// depuis quel tick ; et derriere chaque copie, les vrais cubes que les joueurs ont changes (leurs coffres, leurs fours).
    pub vus: rustc_hash::FxHashSet<Cle>,
    pub tenus: rustc_hash::FxHashMap<Cle, u64>,
    pub derriere: rustc_hash::FxHashMap<Cle, Vec<Cle>>,
    /// Les cubes partis de la memoire (ou qu'on sauve) dont la difference se calcule encore, avec le numero de la demande :
    /// jusqu'a ce qu'elle soit ecrite, c'est ici qu'on les relit.
    a_ecrire: rustc_hash::FxHashMap<Cle, (u64, Cube)>,
    numero: u64,
    ecrits_retour: mpsc::Sender<Ecrit>,
    ecrits: Mutex<mpsc::Receiver<Ecrit>>,
    /// La base (ouverte au premier usage), s'il y a un dossier. L'Astral lit celle de la Terre.
    base: Option<Arc<Mutex<Base>>>,
    /// Sur la Terre, quand l'Astral est ouvert : les cubes changes qu'il n'a pas encore vus. Dans l'Astral : les cubes de la
    /// Terre changes depuis la derniere sauvegarde, tels qu'elle les a en memoire.
    reflet: Option<HashSet<Cle>>,
    miroir: rustc_hash::FxHashMap<Cle, Cube>,
}

impl Default for Etat {
    fn default() -> Etat {
        let (retour, finis) = mpsc::channel();
        let (ecrits_retour, ecrits) = mpsc::channel();
        Etat {
            changes: HashSet::new(),
            emballes: Default::default(),
            sur_place: Default::default(),
            demandes: HashSet::new(),
            retour,
            finis: Mutex::new(finis),
            prets: Default::default(),
            toits_prets: Default::default(),
            toits: Default::default(),
            toits_changes: HashSet::new(),
            vus: Default::default(),
            tenus: Default::default(),
            derriere: Default::default(),
            a_ecrire: Default::default(),
            numero: 0,
            ecrits_retour,
            ecrits: Mutex::new(ecrits),
            base: None,
            reflet: None,
            miroir: Default::default(),
        }
    }
}

impl Etat {
    /// Un bloc du cube `k` vient de changer.
    pub fn change(&mut self, k: Cle) {
        self.changes.insert(k);
        self.emballes.remove(&k);
        if let Some(r) = &mut self.reflet {
            r.insert(k);
        }
    }
}

/// La difference d'un cube avec celui de la generation : None s'il est le meme.
pub fn difference(genere: &Cube, ici: &Cube) -> Option<Vec<u8>> {
    // (La neige de la saison ne se sauve pas.)
    let nu = crate::hiver::sans_neige(|| genere.clone(), ici);
    let ici = nu.as_ref().unwrap_or(ici);
    if genere == ici {
        return None;
    }
    let mut cases = Vec::new();
    for i in 0..4096 {
        let (x, y, z) = (i % 16, i / 256, (i / 16) % 16);
        let (a, b) = (genere.get(x, y, z), ici.get(x, y, z));
        if a != b {
            cases.push((i as u16, b));
        }
    }
    let (art_g, text_g) = parures(genere);
    let (art_i, text_i) = parures(ici);
    // Beaucoup de cases changees : le cube entier, plus court.
    if cases.len() > 600 || art_g != art_i || text_g != text_i {
        let mut out = vec![1u8];
        out.extend(cube::emballer(ici));
        return Some(out);
    }
    let mut out = vec![0u8];
    out.extend_from_slice(&(cases.len() as u16).to_le_bytes());
    for (i, (b, m)) in cases {
        out.extend_from_slice(&i.to_le_bytes());
        out.extend_from_slice(&b.to_le_bytes());
        out.push(m);
    }
    Some(out)
}

fn parures(c: &Cube) -> (std::collections::BTreeMap<u16, u64>, std::collections::BTreeMap<u16, String>) {
    match c {
        Cube::Plein(c) => (c.art.clone(), c.text.clone()),
        Cube::Uniforme { .. } => Default::default(),
    }
}

/// Et l'inverse : le cube, a partir de celui de la generation et de sa difference.
pub fn appliquer(genere: &Cube, diff: &[u8]) -> Option<Cube> {
    match *diff.first()? {
        1 => cube::deballer(&diff[1..]),
        0 => {
            let n = u16::from_le_bytes(diff.get(1..3)?.try_into().ok()?) as usize;
            if diff.len() != 3 + n * 7 {
                return None;
            }
            let mut col = shared::chunk::Chunk::vide();
            col.poser_cube(0, genere);
            for k in 0..n {
                let o = 3 + k * 7;
                let i = u16::from_le_bytes(diff[o..o + 2].try_into().ok()?) as usize;
                let b = blocks::B::from_le_bytes(diff[o + 2..o + 6].try_into().ok()?);
                if i >= 4096 {
                    return None;
                }
                col.b[i] = b;
                col.m[i] = diff[o + 6];
            }
            col.compact();
            col.cube(0)
        }
        _ => None,
    }
}

/// La base des cubes d'un monde : un journal d'enregistrements (cle, difference), et son index en memoire.
pub struct Base {
    chemin: PathBuf,
    fichier: File,
    /// Ou commence la difference de chaque cube dans le fichier, et sa longueur.
    index: HashMap<Cle, (u64, u32)>,
    /// Les hauteurs de cubes gardees dans chaque colonne.
    par_colonne: HashMap<(i32, i32), Vec<i32>>,
    /// La taille du fichier, et ce que les enregistrements encore valables y prennent.
    taille: u64,
    utile: u64,
}

/// En-tete d'un enregistrement : 0xC5, la cle (3 x i32), la longueur (u32, `EFFACE` : le cube est celui de la
/// generation), la somme de la difference (u32).
const ENTETE: u64 = 1 + 12 + 4 + 4;
const EFFACE: u32 = u32::MAX;

fn somme(d: &[u8]) -> u32 {
    d.iter().fold(0x811c_9dc5u32, |h, b| (h ^ *b as u32).wrapping_mul(0x0100_0193))
}

impl Base {
    /// Ouvre la base (la cree au besoin) et refait son index ; une fin abimee (coupure pendant une ecriture) est
    /// laissee de cote, et la suite s'ecrit par-dessus.
    pub fn ouvrir(chemin: &Path) -> std::io::Result<Base> {
        let mut fichier = OpenOptions::new().read(true).write(true).create(true).truncate(false).open(chemin)?;
        let mut tout = Vec::new();
        fichier.read_to_end(&mut tout)?;
        let mut index = HashMap::new();
        let mut pos = 0usize;
        while pos + ENTETE as usize <= tout.len() && tout[pos] == 0xC5 {
            let lire = |o: usize| i32::from_le_bytes(tout[o..o + 4].try_into().unwrap());
            let k = [lire(pos + 1), lire(pos + 5), lire(pos + 9)];
            let n = u32::from_le_bytes(tout[pos + 13..pos + 17].try_into().unwrap());
            let s = u32::from_le_bytes(tout[pos + 17..pos + 21].try_into().unwrap());
            let debut = pos + ENTETE as usize;
            if n == EFFACE {
                index.remove(&k);
                pos = debut;
                continue;
            }
            let Some(d) = tout.get(debut..debut + n as usize) else { break };
            if somme(d) != s {
                break;
            }
            index.insert(k, (debut as u64, n));
            pos = debut + n as usize;
        }
        let taille = pos as u64;
        fichier.set_len(taille)?;
        let utile = index.values().map(|(_, n)| ENTETE + *n as u64).sum();
        let mut par_colonne: HashMap<(i32, i32), Vec<i32>> = HashMap::new();
        for k in index.keys() {
            par_colonne.entry((k[0], k[2])).or_default().push(k[1]);
        }
        Ok(Base { chemin: chemin.to_path_buf(), fichier, index, par_colonne, taille, utile })
    }

    /// Les cubes gardes de cette colonne.
    fn de_la_colonne(&self, cx: i32, cz: i32) -> Vec<Cle> {
        self.par_colonne.get(&(cx, cz)).into_iter().flatten().map(|&cy| [cx, cy, cz]).collect()
    }

    /// Les colonnes ou un cube a change.
    pub fn colonnes(&self) -> impl Iterator<Item = (i32, i32)> + '_ {
        self.index.keys().map(|k| (k[0], k[2]))
    }

    #[cfg(test)]
    pub fn a(&self, k: &Cle) -> bool {
        self.index.contains_key(k)
    }

    /// Ou lire la difference du cube `k` (pour un fil qui ouvre le fichier de son cote).
    pub fn place(&self, k: &Cle) -> Option<(u64, u32)> {
        self.index.get(k).copied()
    }

    pub fn lire(&mut self, k: &Cle) -> Option<Vec<u8>> {
        let (o, n) = *self.index.get(k)?;
        let mut d = vec![0u8; n as usize];
        self.fichier.seek(SeekFrom::Start(o)).ok()?;
        self.fichier.read_exact(&mut d).ok()?;
        Some(d)
    }

    /// Ecrit la difference du cube `k` (None : il est redevenu celui de la generation, et s'efface).
    pub fn ecrire(&mut self, k: Cle, diff: Option<&[u8]>) -> std::io::Result<()> {
        if diff.is_none() && !self.index.contains_key(&k) {
            return Ok(());
        }
        let mut rec = Vec::with_capacity(ENTETE as usize + diff.map_or(0, |d| d.len()));
        rec.push(0xC5);
        for v in k {
            rec.extend_from_slice(&v.to_le_bytes());
        }
        rec.extend_from_slice(&diff.map_or(EFFACE, |d| d.len() as u32).to_le_bytes());
        rec.extend_from_slice(&diff.map_or(0, somme).to_le_bytes());
        if let Some(d) = diff {
            rec.extend_from_slice(d);
        }
        self.fichier.seek(SeekFrom::Start(self.taille))?;
        self.fichier.write_all(&rec)?;
        if let Some((_, n)) = self.index.remove(&k) {
            self.utile -= ENTETE + n as u64;
            if let Some(l) = self.par_colonne.get_mut(&(k[0], k[2])) {
                l.retain(|cy| *cy != k[1]);
                if l.is_empty() {
                    self.par_colonne.remove(&(k[0], k[2]));
                }
            }
        }
        if let Some(d) = diff {
            self.index.insert(k, (self.taille + ENTETE, d.len() as u32));
            self.par_colonne.entry((k[0], k[2])).or_default().push(k[1]);
            self.utile += ENTETE + d.len() as u64;
        }
        self.taille += rec.len() as u64;
        Ok(())
    }

    /// Pousse sur le disque ; recopie le journal sans ses vieilles versions s'il y en a trop.
    pub fn fixer(&mut self) -> std::io::Result<()> {
        self.fichier.sync_data()?;
        if self.taille > 1 << 20 && self.utile * 2 < self.taille {
            self.recopier()?;
        }
        Ok(())
    }

    fn recopier(&mut self) -> std::io::Result<()> {
        let mut neuf = self.chemin.clone().into_os_string();
        neuf.push(".neuf");
        let neuf = PathBuf::from(neuf);
        let mut cles: Vec<Cle> = self.index.keys().copied().collect();
        cles.sort_unstable();
        {
            let _ = std::fs::remove_file(&neuf);
            let mut b = Base::ouvrir(&neuf)?;
            for k in cles {
                if let Some(d) = self.lire(&k) {
                    b.ecrire(k, Some(&d))?;
                }
            }
            b.fichier.sync_all()?;
        }
        std::fs::rename(&neuf, &self.chemin)?;
        *self = Base::ouvrir(&self.chemin)?;
        Ok(())
    }

    #[cfg(test)]
    pub fn taille(&self) -> u64 {
        self.taille
    }
}

/// Lit la difference du cube `k` a sa place dans le fichier, d'un autre fil.
fn lire_a(chemin: &Path, (o, n): (u64, u32)) -> Option<Vec<u8>> {
    let mut f = File::open(chemin).ok()?;
    f.seek(SeekFrom::Start(o)).ok()?;
    let mut d = vec![0u8; n as usize];
    f.read_exact(&mut d).ok()?;
    Some(d)
}

/// Le cube de la generation : celui de la Terre d'une partie (`terre`), ou celui de tous.
fn generer(terre: &Option<Arc<dyn Source>>, dim: shared::terre::Terre, seed: shared::gen::Seed, k: Cle) -> Cube {
    match terre {
        Some(s) => s.cube(k[0], k[1], k[2]),
        None => cube::generer(dim, seed, k[0], k[1], k[2]),
    }
}

impl World {
    /// Le cube `k` tel que la generation le fait.
    pub fn cube_genere(&self, k: Cle) -> Cube {
        generer(&self.terre, self.dim, self.graine(), k)
    }

    fn toit_genere(&self, cx: i32, cz: i32) -> [i32; 256] {
        match &self.terre {
            Some(s) => s.toit(cx, cz),
            None => cube::toit_genere(self.dim, self.graine(), cx, cz),
        }
    }

    fn chemin_base(&self) -> Option<PathBuf> {
        // L'Astral lit les cubes de la Terre.
        let dim = if shared::terre::fige(self.dim) { shared::terre::GLOBE } else { self.dim };
        self.dir.as_ref().map(|d| d.join(format!("{}cubes.base", shared::terre::prefixe(dim))))
    }

    /// La base du monde, ouverte au premier usage.
    fn base(&mut self) -> Option<MutexGuard<'_, Base>> {
        if self.cubes.base.is_none() {
            // Deux mains sur un meme journal l'abimeraient : l'Astral n'a que celle que la Terre lui prete.
            if shared::terre::fige(self.dim) {
                return None;
            }
            let chemin = self.chemin_base()?;
            match Base::ouvrir(&chemin) {
                Ok(b) => self.cubes.base = Some(Arc::new(Mutex::new(b))),
                Err(e) => {
                    eprintln!("base des cubes {} : {e}", chemin.display());
                    return None;
                }
            }
        }
        self.cubes.base.as_ref().map(|b| b.lock().unwrap_or_else(|e| e.into_inner()))
    }

    /// Le cube `k` est-il charge ?
    pub fn cube_charge(&self, k: Cle) -> bool {
        self.chunks.get(&(k[0], k[2])).is_some_and(|c| c.c.a_le_cube(k[1]))
    }

    /// Le cube `k` est la tout de suite : charge, ou prepare par la reserve.
    pub fn cube_a_portee(&self, k: Cle) -> bool {
        self.cube_charge(k) || self.cubes.prets.contains_key(&k)
    }

    /// Le cube `k` tel que le monde le garde : sa difference appliquee a celui de la generation.
    fn cube_du_disque(&mut self, k: Cle) -> Cube {
        if let Some(c) = self.cubes.a_ecrire.get(&k).map(|e| &e.1).or(self.cubes.miroir.get(&k)) {
            return c.clone();
        }
        let genere = self.cube_genere(k);
        let garde = self.base().and_then(|mut b| b.lire(&k));
        match garde {
            Some(d) => appliquer(&genere, &d).unwrap_or(genere),
            None => genere,
        }
    }

    /// Demande le cube `k` a la reserve, sans attendre : il arrive avec `ranger_cubes`. Un monde fait de colonnes
    /// generees (la mini-planete) les fait d'un coup : tous les cubes de la colonne qui manquent viennent ensemble.
    pub fn demander_cube(&mut self, k: Cle, urgence: shared::fils::Urgence) {
        if self.cube_a_portee(k) || self.cubes.demandes.contains(&k) {
            return;
        }
        if let Some(c) = self.cubes.a_ecrire.get(&k).map(|e| &e.1).or(self.cubes.miroir.get(&k)) {
            let c = c.clone();
            self.cubes.prets.insert(k, (c, None, None));
            return;
        }
        let lot: Vec<Cle> = if (0..cube::CUBES_PAYS).contains(&k[1]) && !shared::terre::globe(self.dim) {
            (0..cube::CUBES_PAYS).map(|cy| [k[0], cy, k[2]]).filter(|c| !self.cube_a_portee(*c) && !self.cubes.demandes.contains(c)).collect()
        } else {
            vec![k]
        };
        let (dim, seed, terre, retour) = (self.dim, self.graine(), self.terre.clone(), self.cubes.retour.clone());
        let places: Vec<Option<(u64, u32)>> = lot.iter().map(|c| self.base().and_then(|b| b.place(c))).collect();
        let chemin = self.chemin_base();
        // La ou personne n'a rien change, il arrive deja sous la neige de la saison (voir `hiver`).
        let hiver = self.hiver.quand.filter(|_| self.terre.is_some() && self.colonne_intacte(k[0], k[2])).map(|q| (q, self.hiver.gardes.clone()));
        self.cubes.demandes.extend(lot.iter().copied());
        let envoi = lot.clone();
        if !shared::fils::confier(urgence, move || {
            // Le toit et les milieux de sa colonne partiront avant lui : la Terre les garde prets, le fil du jeu n'a plus
            // qu'a les lire.
            let mut toit = None;
            if let (Some(s), Some(k)) = (&terre, envoi.first()) {
                toit = Some(s.toit(k[0], k[2]));
                shared::planete::source::noter_milieux(k[0], k[2], s.milieux(k[0], k[2]));
            }
            for (k, place) in envoi.into_iter().zip(places) {
                let genere = generer(&terre, dim, seed, k);
                let mut c = match place.zip(chemin.clone()).and_then(|(p, c)| lire_a(&c, p)) {
                    Some(d) => appliquer(&genere, &d).unwrap_or(genere),
                    None => genere,
                };
                if let (Some((q, gardes)), Some(s), Some(t)) = (&hiver, &terre, &mut toit) {
                    if let Some(m) = crate::hiver::manteau(gardes, &**s, k, *q, t, &c) {
                        m.monter(t);
                        c = m.couvrir(k[1], c);
                    }
                }
                let copie = shared::terre::globe(dim) && !shared::planete::globe::cube_vrai(k);
                let octets = (!copie).then(|| Arc::new(cube::emballer(&c)));
                let _ = retour.send(Fini { k, cube: c, octets, toit: toit.take(), neige: hiver.as_ref().map(|h| h.0) });
            }
        }) {
            for c in lot {
                self.cubes.demandes.remove(&c);
            }
        }
    }

    /// Personne n'a rien change dans cette colonne.
    fn colonne_intacte(&mut self, cx: i32, cz: i32) -> bool {
        let ici = |k: &Cle| (k[0], k[2]) == (cx, cz);
        let touchee = self.chunks.get(&(cx, cz)).is_some_and(|c| c.c.cubes().any(|cy| self.cubes.changes.contains(&[cx, cy, cz])));
        if touchee || self.cubes.a_ecrire.keys().any(ici) || self.cubes.miroir.keys().any(ici) {
            return false;
        }
        self.base().is_none_or(|b| b.de_la_colonne(cx, cz).is_empty())
    }

    /// Range les cubes que la reserve a finis.
    pub fn ranger_cubes(&mut self) {
        let finis: Vec<Fini> = self.cubes.finis.lock().unwrap_or_else(|e| e.into_inner()).try_iter().collect();
        for Fini { k, cube, octets, toit, neige } in finis {
            if let Some(t) = toit.filter(|_| !self.cubes.toits.contains_key(&(k[0], k[2]))) {
                self.cubes.toits_prets.insert((k[0], k[2]), t);
            }
            // Demande depassee : charge sur place entre-temps.
            if self.cubes.demandes.remove(&k) && !self.cube_charge(k) {
                // La Terre a change pendant qu'on lisait : son double suit.
                let neuf = self.cubes.miroir.get(&k).cloned().map(|c| (c, None, None));
                self.cubes.prets.insert(k, neuf.unwrap_or((cube, octets, neige)));
            }
        }
    }

    /// Charge le cube `k` : prepare d'avance, ou lu et genere sur place.
    pub fn charger_cube(&mut self, k: Cle) {
        if self.cube_charge(k) {
            return;
        }
        self.cubes.demandes.remove(&k);
        let (c, neige) = match self.cubes.prets.remove(&k) {
            Some((c, octets, neige)) => {
                if let Some(o) = octets {
                    self.cubes.emballes.insert(k, o);
                }
                (c, neige)
            }
            None => (self.cube_du_disque(k), None),
        };
        let copie = self.copie(k);
        let c = if copie { self.recopier_les_changes(k, c) } else { c };
        self.toit(k[0], k[2]);
        let top = self.cubes.toits[&(k[0], k[2])].iter().copied().max().unwrap_or(0);
        // Lot C5 : un cube de la hauteur d'un pays (0 a 384, toute la mini-planete) se range dans une colonne de 24 cubes qui
        // commence au cube 0, comme celle d'un pays : le code qui lit `i / 256` comme la hauteur y reste juste. Les
        // autres (un monde sans bornes) dans une colonne qui ne garde que ses cubes.
        let fenetre = (0..cube::CUBES_PAYS).contains(&k[1]) && !shared::terre::globe(self.dim);
        let col = self.chunks.entry((k[0], k[2])).or_insert_with(|| SChunk { c: if fenetre { shared::chunk::Chunk::fenetre_vide() } else { shared::chunk::Chunk::vide() }, modified: false, top });
        col.c.poser_cube(k[1], &c);
        if let Cube::Plein(p) = &c {
            if !copie && p.m.palette(|m| m > shared::liquide::CM) && p.b.palette(shared::liquide::liquide) {
                for i in 0..4096usize {
                    let (x, z, y) = (i % 16, (i / 16) % 16, i / 256);
                    self.reveiller_case(c.get(x, y, z), [k[0] * 16 + x as i32, k[1] * 16 + y as i32, k[2] * 16 + z as i32], (y < 15).then(|| c.get(x, y + 1, z)));
                }
            }
        }
        if let Cube::Plein(p) = &c {
            // Une terre gorgee de petrole fait sa flaque avant qu'on y soit.
            if !copie && p.b.palette(|b| b == shared::apport::SUINTEMENT) {
                let ou = (0..4096usize).map(|i| (i % 16, (i / 16) % 16, i / 256)).filter(|(x, z, y)| matches!(c.get(*x, *y, *z), (shared::apport::SUINTEMENT, m) if m & 1 == 0));
                self.eaux.suintements.extend(ou.map(|(x, z, y)| [k[0] * 16 + x as i32, k[1] * 16 + y as i32, k[2] * 16 + z as i32]));
            }
        }
        if !copie {
            self.reveiller_le_bord(k);
            self.neige_arrive(k, neige);
            self.ticks_reviennent((k[0], k[2]), |y| y >> 4 == k[1]);
            if matches!(&c, Cube::Plein(p) if p.b.palette(|b| b == blocks::FIRE)) {
                let feux = (0..4096usize).map(|i| (i % 16, i / 256, (i / 16) % 16)).filter(|(x, y, z)| c.get(*x, *y, *z).0 == blocks::FIRE);
                feux.for_each(|(x, y, z)| self.reveiller_feu([k[0] * 16 + x as i32, k[1] * 16 + y as i32, k[2] * 16 + z as i32]));
            }
        }
        // Les circuits et les lieux du cube (comme `ensure` pour une colonne) ; dans une copie, aucun : ils n'ont qu'une
        // adresse, la vraie.
        let a_voir = match &c {
            Cube::Plein(p) => !copie && p.b.palette(|b| blocks::is_signal(b) || crate::world::is_poi(b, 255)),
            Cube::Uniforme { .. } => false,
        };
        if a_voir {
            for y in 0..16 {
                for z in 0..16 {
                    for x in 0..16 {
                        let (b, m) = c.get(x, y, z);
                        let p = [k[0] * 16 + x as i32, k[1] * 16 + y as i32, k[2] * 16 + z as i32];
                        if blocks::is_signal(b) {
                            self.signal.insert(p);
                            self.signal_spots.push(p);
                            if shared::science::electrique(b) {
                                self.science.sales.push(p);
                            }
                        }
                        if crate::world::is_poi(b, m) {
                            self.pois.entry((k[0], k[2])).or_default().push(p);
                        }
                    }
                }
            }
        }
    }

    /// La Terre : ce cube est au-dela d'une arete ou du bord d'une couche, la copie de ce qu'il y a ailleurs. Il ne se
    /// sauve pas.
    fn copie(&self, k: Cle) -> bool {
        shared::terre::globe(self.dim) && !shared::planete::globe::cube_vrai(k)
    }

    /// Une copie montre aussi ce que les joueurs ont change dans les vraies cases.
    fn recopier_les_changes(&mut self, k: Cle, c: Cube) -> Cube {
        let vraies = shared::planete::globe::vraies(k);
        let mut cles: Vec<Cle> = vraies.iter().flatten().map(|q| q.map(|v| v >> 4)).collect();
        cles.sort_unstable();
        cles.dedup();
        cles.retain(|q| self.cubes.changes.contains(q) || self.cubes.a_ecrire.contains_key(q) || self.cubes.miroir.contains_key(q) || self.base().is_some_and(|b| b.place(q).is_some()));
        if cles.is_empty() {
            return c;
        }
        self.cubes.derriere.insert(k, cles.clone());
        let changes: HashMap<Cle, Cube> = cles.into_iter().map(|q| (q, self.chunks.get(&(q[0], q[2])).and_then(|s| s.c.cube(q[1])).unwrap_or_else(|| self.cube_du_disque(q)))).collect();
        // Chaque vraie face a son orientation : ses blocs tournent d'autant.
        let ici = k.map(|v| v * 16 + 8);
        let tours: HashMap<Cle, u8> = changes.keys().map(|q| (*q, shared::planete::globe::quarts(q.map(|v| v * 16 + 8), ici))).collect();
        Cube::de(|x, y, z| match vraies[y << 8 | z << 4 | x].and_then(|q| Some((q, changes.get(&q.map(|v| v >> 4))?))) {
            Some((q, v)) => {
                let (b, m) = v.get((q[0] & 15) as usize, (q[1] & 15) as usize, (q[2] & 15) as usize);
                (b, shared::hinagata::turn_couture(b, m, tours[&q.map(|v| v >> 4)]))
            }
            None => c.get(x, y, z),
        })
    }

    /// Le cube `k` emballe pour le reseau, charge au besoin.
    pub fn octets_cube(&mut self, k: Cle) -> Arc<Vec<u8>> {
        if let Some(e) = self.cubes.emballes.get(&k) {
            return e.clone();
        }
        self.charger_cube(k);
        let c = self.chunks[&(k[0], k[2])].c.cube(k[1]).unwrap_or(Cube::AIR);
        let e = Arc::new(cube::emballer(&c));
        self.cubes.emballes.insert(k, e.clone());
        e
    }

    /// Le toit de la colonne (cx, cz) : celui de la generation, puis suivi a chaque bloc pose ou retire (`toit_suit`).
    pub fn toit(&mut self, cx: i32, cz: i32) -> Arc<[i32; 256]> {
        if let Some(t) = self.cubes.toits.get(&(cx, cz)) {
            return t.clone();
        }
        let de_surface = shared::terre::globe(self.dim) && shared::planete::globe::couche_de_z(cz as f64 * 16.0) == 0;
        if de_surface && !shared::planete::globe::sur_face(cx * 16, cz * 16) {
            let t = Arc::new(std::array::from_fn(|i| {
                let Some([x, _, z]) = shared::planete::globe::bloc([cx * 16 + (i % 16) as i32, 0, cz * 16 + (i / 16) as i32]) else { return i32::MIN };
                self.toit(x >> 4, z >> 4)[((z & 15) * 16 + (x & 15)) as usize]
            }));
            self.cubes.toits.insert((cx, cz), t);
            return self.cubes.toits[&(cx, cz)].clone();
        }
        let t = Arc::new(self.cubes.toits_prets.remove(&(cx, cz)).unwrap_or_else(|| self.toit_genere(cx, cz)));
        self.cubes.toits.insert((cx, cz), t.clone());
        // Les cubes sauves de la colonne peuvent l'avoir monte (un bloc pose au-dessus) : on les regarde.
        let mut cles: Vec<Cle> = self.cubes.base.as_ref().map(|b| b.lock().unwrap_or_else(|e| e.into_inner()).de_la_colonne(cx, cz)).unwrap_or_default();
        cles.extend(self.cubes.a_ecrire.keys().chain(self.cubes.miroir.keys()).filter(|k| (k[0], k[2]) == (cx, cz)));
        for k in cles {
            let c = self.cube_du_disque(k);
            for y in 0..16 {
                for z in 0..16 {
                    for x in 0..16 {
                        if c.get(x, y, z).0 != blocks::AIR {
                            let h = k[1] * 16 + y as i32;
                            let t = Arc::make_mut(self.cubes.toits.get_mut(&(cx, cz)).unwrap());
                            if h > t[z * 16 + x] {
                                t[z * 16 + x] = h;
                            }
                        }
                    }
                }
            }
        }
        self.cubes.toits[&(cx, cz)].clone()
    }

    /// Un bloc vient d'etre pose ou retire en `p` : le toit de sa colonne suit.
    pub fn toit_suit(&mut self, p: [i32; 3], b: blocks::B) {
        let (cx, cz, k) = (p[0] >> 4, p[2] >> 4, ((p[2] & 15) * 16 + (p[0] & 15)) as usize);
        let haut = self.toit(cx, cz)[k];
        if b != blocks::AIR && p[1] > haut {
            Arc::make_mut(self.cubes.toits.get_mut(&(cx, cz)).unwrap())[k] = p[1];
            self.cubes.toits_changes.insert((cx, cz));
        } else if b == blocks::AIR && p[1] == haut {
            // Le toit s'en va : on descend jusqu'au prochain bloc, dans ce qui est charge ; plus bas, la generation.
            let mut y = haut - 1;
            let genere = self.toit_genere(cx, cz)[k];
            while y > genere && self.get([p[0], y, p[2]]).is_some_and(|(b, _)| b == blocks::AIR) {
                y -= 1;
            }
            Arc::make_mut(self.cubes.toits.get_mut(&(cx, cz)).unwrap())[k] = y;
            self.cubes.toits_changes.insert((cx, cz));
        }
    }

    /// Confie a la reserve la difference de ces cubes changes (les plus lents a sauver sont ceux qu'il faut regenerer pour
    /// comparer) ; `ranger_ecrits` les ecrira.
    fn confier_ecrits(&mut self, cles: Vec<Cle>) {
        if self.dir.is_none() || shared::terre::fige(self.dim) {
            return;
        }
        for k in cles {
            if self.copie(k) {
                continue;
            }
            let Some(ici) = self.chunks.get(&(k[0], k[2])).and_then(|c| c.c.cube(k[1])) else { continue };
            self.cubes.numero += 1;
            let n = self.cubes.numero;
            self.cubes.a_ecrire.insert(k, (n, ici.clone()));
            let (dim, seed, terre, retour) = (self.dim, self.graine(), self.terre.clone(), self.cubes.ecrits_retour.clone());
            if !shared::fils::confier(shared::fils::Urgence::Urgent, move || {
                let _ = retour.send((k, n, difference(&generer(&terre, dim, seed, k), &ici)));
            }) {
                let (n, ici) = &self.cubes.a_ecrire[&k];
                let _ = self.cubes.ecrits_retour.send((k, *n, difference(&self.cube_genere(k), ici)));
            }
        }
    }

    /// Ecrit une difference calculee, si le cube n'a pas ete redemande depuis.
    fn ecrire_diff(&mut self, (k, n, d): Ecrit) {
        if self.cubes.a_ecrire.get(&k).is_none_or(|e| e.0 != n) {
            return;
        }
        if let Some(mut b) = self.base() {
            if let Err(e) = b.ecrire(k, d.as_deref()) {
                eprintln!("base des cubes : {e}");
            }
        }
        self.cubes.a_ecrire.remove(&k);
    }

    /// Ecrit ce que la reserve a fini de comparer.
    pub fn ranger_ecrits(&mut self) {
        let finis: Vec<Ecrit> = self.cubes.ecrits.lock().unwrap_or_else(|e| e.into_inner()).try_iter().collect();
        for e in finis {
            self.ecrire_diff(e);
        }
    }

    /// Ecrit dans la base les cubes changes depuis la derniere fois, et attend qu'ils y soient tous.
    pub fn sauver_cubes(&mut self) {
        let changes: Vec<Cle> = self.cubes.changes.drain().collect();
        if self.dir.is_none() || shared::terre::fige(self.dim) {
            return;
        }
        self.confier_ecrits(changes);
        while !self.cubes.a_ecrire.is_empty() {
            let recu = self.cubes.ecrits.lock().unwrap_or_else(|e| e.into_inner()).recv_timeout(std::time::Duration::from_secs(30));
            match recu {
                Ok(e) => self.ecrire_diff(e),
                // Un calcul perdu (son fil est tombe) : on le refait ici, rien ne se perd.
                Err(_) => {
                    let reste: Vec<(Cle, u64, Cube)> = self.cubes.a_ecrire.iter().map(|(k, (n, c))| (*k, *n, c.clone())).collect();
                    for (k, n, c) in reste {
                        let d = difference(&self.cube_genere(k), &c);
                        self.ecrire_diff((k, n, d));
                    }
                }
            }
        }
        if let Some(mut b) = self.base() {
            if let Err(e) = b.fixer() {
                eprintln!("base des cubes : {e}");
            }
        }
    }

    /// Libere les cubes que personne ne regarde, en sauvant ceux qui ont change ; une colonne vide s'en va.
    pub fn decharger_cubes(&mut self, mut garde: impl FnMut(&Cle) -> bool) {
        let partir: Vec<Cle> = self.chunks.iter().flat_map(|(&(cx, cz), c)| c.c.cubes().map(move |cy| [cx, cy, cz])).filter(|k| !garde(k)).collect();
        self.ranger_ecrits();
        // Ce que la reserve a prepare attend son joueur ; on n'en fait le tri que s'il s'accumule.
        if self.cubes.prets.len() > 4096 {
            self.cubes.prets.retain(|k, _| garde(k));
        }
        // Un toit dont aucun cube n'attend plus ne servira pas.
        let attendues: HashSet<(i32, i32)> = self.cubes.prets.keys().map(|k| (k[0], k[2])).collect();
        self.cubes.toits_prets.retain(|c, _| attendues.contains(c));
        if partir.is_empty() {
            return;
        }
        if !self.eaux_dorment() {
            let partis: HashSet<Cle> = partir.iter().copied().collect();
            self.eaux_rendre(|p| partis.contains(&cle_de(p)));
        }
        // Ceux qui partent changes seulement : les autres attendent la sauvegarde du monde.
        let a_sauver: Vec<Cle> = partir.iter().filter(|k| self.cubes.changes.remove(*k)).copied().collect();
        self.confier_ecrits(a_sauver);
        let partis: HashSet<Cle> = partir.iter().copied().collect();
        self.signal.retain(|p| !partis.contains(&cle_de(*p)));
        for k in partir {
            self.cubes.emballes.remove(&k);
            self.cubes.derriere.remove(&k);
            if let Some(l) = self.pois.get_mut(&(k[0], k[2])) {
                l.retain(|p| cle_de(*p) != k);
            }
            let vide = match self.chunks.get_mut(&(k[0], k[2])) {
                Some(c) if c.c.bas == 0 && c.c.presents.len() == cube::CUBES_PAYS as usize => {
                    c.c.vider_cube(k[1]);
                    c.c.presents.iter().all(|p| !p)
                }
                Some(c) => {
                    c.c.retirer_cube(k[1]);
                    c.c.presents.is_empty()
                }
                None => false,
            };
            if vide {
                self.chunks.remove(&(k[0], k[2]));
                self.pois.remove(&(k[0], k[2]));
                self.cubes.toits.remove(&(k[0], k[2]));
            }
        }
    }

    /// L'Astral s'ouvre : la Terre lui prete sa base, et ce qu'elle a change en memoire ; elle notera la suite.
    pub fn preter(&mut self) -> (Option<Arc<Mutex<Base>>>, Vec<(Cle, Cube)>) {
        drop(self.base());
        let cles: HashSet<Cle> = self.cubes.changes.iter().chain(self.cubes.a_ecrire.keys()).copied().collect();
        self.cubes.reflet = Some(cles);
        (self.cubes.base.clone(), self.refleter())
    }

    /// L'Astral se ferme : plus rien a noter.
    pub fn reprendre(&mut self) {
        self.cubes.reflet = None;
    }

    /// Les cubes changes depuis la derniere fois, tels qu'ils sont maintenant.
    pub fn refleter(&mut self) -> Vec<(Cle, Cube)> {
        let Some(cles) = self.cubes.reflet.as_mut().map(std::mem::take) else { return vec![] };
        let mut lus = Vec::new();
        for k in cles {
            if !self.copie(k) {
                let ici = self.chunks.get(&(k[0], k[2])).and_then(|c| c.c.cube(k[1]));
                let c = ici.unwrap_or_else(|| self.cube_du_disque(k));
                // (L'Astral n'a pas de saisons.)
                lus.push((k, crate::hiver::sans_neige(|| self.cube_genere(k), &c).unwrap_or(c)));
            }
        }
        lus
    }

    /// L'Astral recoit la base de la Terre.
    pub fn emprunter(&mut self, base: Option<Arc<Mutex<Base>>>) {
        self.cubes.base = base;
    }

    /// Un cube de la Terre a change : son double, dans l'Astral, devient le meme, case par case.
    pub fn suivre(&mut self, k: Cle, neuf: Cube) {
        self.cubes.miroir.insert(k, neuf.clone());
        if self.cubes.prets.contains_key(&k) {
            self.cubes.prets.insert(k, (neuf.clone(), None, None));
        }
        let Some(vieux) = self.chunks.get(&(k[0], k[2])).and_then(|c| c.c.cube(k[1])) else { return };
        let (art_v, text_v) = parures(&vieux);
        let (art_n, text_n) = parures(&neuf);
        self.libre = true;
        for i in 0..4096usize {
            let (x, y, z, j) = (i % 16, i / 256, (i / 16) % 16, i as u16);
            let p = [k[0] * 16 + x as i32, k[1] * 16 + y as i32, k[2] * 16 + z as i32];
            let (b, m) = neuf.get(x, y, z);
            if (b, m) != vieux.get(x, y, z) {
                self.set(p, b, m);
            }
            let brut = art_n.get(&j).copied().unwrap_or(0);
            if brut != 0 || art_v.contains_key(&j) {
                self.set_wet(p, brut & shared::mizu::WET != 0);
                self.set_art(p, brut);
            }
            if text_n.get(&j) != text_v.get(&j) {
                self.set_text(p, text_n.get(&j).map_or("", |t| t));
            }
        }
        self.libre = false;
    }

    /// La taille de la base des cubes sur le disque (0 sans base).
    #[cfg(test)]
    pub fn taille_base(&mut self) -> u64 {
        self.base().map_or(0, |b| b.taille())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dossier(nom: &str) -> PathBuf {
        let d = PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../target/essais-cubes")).join(nom);
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    /// Un monde cubique : la mini-planete, chargee cube par cube.
    fn monde(d: &Path) -> World {
        let mut w = World::open(77, Some(d.to_path_buf()), shared::terre::PLANETE);
        w.cubique = true;
        w
    }

    /// Un cube change qui quitte la memoire se relit change, meme avant que sa difference soit ecrite ; change de nouveau
    /// entre-temps, c'est le dernier etat qui reste.
    #[test]
    fn un_cube_parti_change_se_relit_change() {
        let d = dossier("parti-change");
        let p = [5, 200, 5];
        let mut w = monde(&d);
        for tour in 0..20 {
            let b = if tour % 2 == 0 { blocks::STONE } else { blocks::DIRT };
            w.charger_cube(cle_de(p));
            w.set(p, b, 0);
            w.decharger_cubes(|_| false);
            assert!(!w.cube_charge(cle_de(p)));
            if tour % 3 == 0 {
                w.demander_cube(cle_de(p), shared::fils::Urgence::Urgent);
            }
            w.charger_cube(cle_de(p));
            assert_eq!(w.get(p).unwrap().0, b, "tour {tour}");
            w.decharger_cubes(|_| false);
        }
        w.sauver_cubes();
        drop(w);
        let mut r = monde(&d);
        r.charger_cube(cle_de(p));
        assert_eq!(r.get(p).unwrap().0, blocks::DIRT);
    }

    /// Un feu relu du disque brule encore, au lieu de rester fige ; un tick qui attendait le retour de son cube le retrouve.
    #[test]
    fn un_feu_relu_du_disque_brule_encore() {
        let d = dossier("feu-relu");
        let (p, q) = ([5, 200, 5], [5, 216, 5]);
        let mut w = monde(&d);
        w.charger_cube(cle_de(p));
        w.set(p, blocks::FIRE, 3);
        w.sauver_cubes();
        drop(w);
        let mut r = monde(&d);
        r.parked.insert((0, 0), vec![(0, q, blocks::SAND)]);
        r.charger_cube(cle_de(p));
        assert!(r.ticked.contains(&(p, blocks::FIRE)) && r.ticks.len() == 1 && r.parked.len() == 1);
        r.charger_cube(cle_de(q));
        assert!(r.ticks.values().any(|t| *t == (q, blocks::SAND)) && r.parked.is_empty());
        let _ = std::fs::remove_dir_all(&d);
    }

    /// Un cube casse puis repose a l'identique ne pese plus rien ; un cube change se rouvre change.
    #[test]
    fn un_cube_repose_a_l_identique_ne_pese_plus_rien() {
        let d = dossier("identique");
        let mut w = monde(&d);
        let k = [1080 >> 4, 150 / 16, 120 >> 4];
        w.charger_cube(k);
        let p = [1080, 150, 120];
        let avant = w.get(p).unwrap();
        assert!(w.set(p, blocks::GOLD_BLOCK, 0));
        w.sauver_cubes();
        assert!(w.taille_base() > 0);
        let mut r = monde(&d);
        r.charger_cube(k);
        assert_eq!(r.get(p), Some((blocks::GOLD_BLOCK, 0)), "rouvert change");
        assert!(r.set(p, avant.0, avant.1));
        r.sauver_cubes();
        assert!(!r.base().unwrap().a(&k), "redevenu celui de la generation : efface");
        let mut s = monde(&d);
        s.charger_cube(k);
        assert_eq!(s.get(p), Some(avant));
        let _ = std::fs::remove_dir_all(&d);
    }

    /// Lot C7 : un monde sans bornes descend a -100 000 et monte a +100 000 ; ce qu'on y pose (bloc, parure, ecrit)
    /// s'y retrouve apres reouverture.
    #[test]
    fn un_monde_sans_bornes_va_de_moins_a_plus_cent_mille() {
        let d = dossier("sans-bornes");
        let ouvrir = || {
            let mut w = World::open(5, Some(d.clone()), shared::terre::JAPON);
            w.cubique = true;
            w
        };
        let mut w = ouvrir();
        let lieux = [[3, -100_000, -7], [3, 100_000, -7], [-40, 150, 9]];
        for p in lieux {
            let k = cle_de(p);
            w.charger_cube(k);
            assert_eq!(w.get(p).map(|x| x.0 == blocks::AIR || p[1] == 150), Some(true), "charge en {p:?}");
            assert!(w.set(p, blocks::GOLD_BLOCK, 0), "pose en {p:?}");
            w.set_art(p, 0x1234);
            w.set_text(p, "tout en bas");
            assert_eq!(w.get(p), Some((blocks::GOLD_BLOCK, 0)));
        }
        w.sauver_cubes();
        let mut r = ouvrir();
        for p in lieux {
            r.charger_cube(cle_de(p));
            assert_eq!(r.get(p), Some((blocks::GOLD_BLOCK, 0)), "rouvert en {p:?}");
            assert_eq!(r.art(p), 0x1234, "parure en {p:?}");
            assert_eq!(r.text(p), Some("tout en bas"), "ecrit en {p:?}");
            assert_eq!(r.get([p[0], p[1] + 16, p[2]]), None, "le cube du dessus n'est pas charge");
        }
        r.decharger_cubes(|_| false);
        assert!(r.chunks.is_empty());
        let _ = std::fs::remove_dir_all(&d);
    }

    /// Le cube charge par la reserve arrive comme sur place ; decharge, il repart et sa colonne aussi.
    #[test]
    fn un_cube_vient_et_repart() {
        let d = dossier("vient");
        let mut w = monde(&d);
        let k = [65, 9, 7];
        w.demander_cube(k, shared::fils::Urgence::Proche);
        let t = std::time::Instant::now();
        while !w.cube_a_portee(k) && t.elapsed().as_secs() < 30 {
            std::thread::sleep(std::time::Duration::from_millis(5));
            w.ranger_cubes();
        }
        w.charger_cube(k);
        let mut sur_place = monde(&d);
        sur_place.charger_cube(k);
        assert_eq!(w.chunks[&(65, 7)].c.cube(9), sur_place.chunks[&(65, 7)].c.cube(9));
        assert_eq!(w.get([65 * 16, 9 * 16 - 1, 7 * 16]), None, "le cube du dessous n'est pas charge");
        w.decharger_cubes(|_| false);
        assert!(w.chunks.is_empty());
        let _ = std::fs::remove_dir_all(&d);
    }

    /// Les differences : une liste courte pour quelques cases, le cube entier pour beaucoup.
    #[test]
    fn les_differences_se_relisent() {
        let base = shared::gen::Seed::current(7);
        let g = cube::generer(shared::terre::JAPON, base, 3, 5, -2);
        let mut col = shared::chunk::Chunk::vide();
        col.poser_cube(0, &g);
        col.b[100] = blocks::GOLD_BLOCK;
        let un = col.cube(0).unwrap();
        let d = difference(&g, &un).unwrap();
        assert!(d.len() < 16, "{} octets", d.len());
        assert_eq!(appliquer(&g, &d), Some(un));
        for i in 0..4096 {
            col.b[i] = blocks::GOLD_BLOCK;
        }
        col.compact();
        let tout = col.cube(0).unwrap();
        let d = difference(&g, &tout).unwrap();
        assert_eq!(d[0], 1);
        assert_eq!(appliquer(&g, &d), Some(tout));
        assert_eq!(difference(&g, &g), None);
    }

    /// La base survit a une fin abimee, et se recopie sans ses vieilles versions.
    #[test]
    fn la_base_se_repare_et_se_tasse() {
        let d = dossier("base");
        let chemin = d.join("cubes.base");
        let mut b = Base::ouvrir(&chemin).unwrap();
        let gros = vec![7u8; 4000];
        for n in 0..600 {
            b.ecrire([n % 3, 0, 0], Some(&gros)).unwrap();
        }
        b.ecrire([9, 9, 9], Some(b"neuf")).unwrap();
        b.fichier.sync_all().unwrap();
        let avant = b.taille();
        b.fixer().unwrap();
        assert!(b.taille() < avant / 10, "tasse : {} -> {}", avant, b.taille());
        assert_eq!(b.lire(&[1, 0, 0]).as_deref(), Some(&gros[..]));
        drop(b);
        // Une ecriture coupee au milieu.
        let mut f = OpenOptions::new().append(true).open(&chemin).unwrap();
        f.write_all(&[0xC5, 1, 2, 3]).unwrap();
        drop(f);
        let mut b = Base::ouvrir(&chemin).unwrap();
        assert_eq!(b.lire(&[9, 9, 9]).as_deref(), Some(&b"neuf"[..]));
        b.ecrire([9, 9, 9], None).unwrap();
        drop(b);
        let b = Base::ouvrir(&chemin).unwrap();
        assert!(!b.a(&[9, 9, 9]));
        let _ = std::fs::remove_dir_all(&d);
    }
}
