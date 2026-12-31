//! Les textures chargees a la demande. L'atlas garde les pages du jeu d'origine, toujours la ; les textures des pays
//! et des mods (autant qu'on veut) n'y entrent que lorsqu'on les voit : chacune recoit une case libre au moment ou un
//! maillage, une icone ou une creature la demande (`place`), et ses pixels partent a la carte graphique a l'image
//! meme (`prendre`). En changeant de monde (`nouveau_monde`), les cases de l'ancien redeviennent libres : la memoire
//! suit ce qu'on voit, pas le nombre de pays du jeu.
//!
//! Le sommet d'un bloc garde le numero de page sur 5 bits (`faces`, `gfx::TVtx`) : `CASES` textures de pays differentes
//! tiennent ensemble dans l'atlas. Au-dela, `pleine` le dit : le jeu oublie celles qu'on ne voit plus et refait ses
//! maillages. Le nombre de textures du jeu, lui, n'est pas borne.
use crate::atlas::{PAGES, TILE};
use shared::blocks::Tile;
use shared::mods::Pack;
use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex, RwLock};

/// Les pages de l'atlas ouvertes aux textures a la demande : la deuxieme, que l'image du jeu laisse vide, puis celles
/// d'apres le panorama et les skins (`gfx::PANO_LAYER`).
const PAGES_LIBRES: std::ops::Range<usize> = PAGES + 2..32;
/// La page de la carte graphique toujours reservee aux textures a la demande.
const PREMIERE: usize = 1;
/// Les cases d'une tuile que l'atlas peut porter a la fois.
#[cfg(test)]
const CASES: usize = (PAGES_LIBRES.end - PAGES_LIBRES.start + 1) * 1024;
/// Cote, en tuiles, de la texture d'un modele de creature.
const MODELE: usize = crate::models::CELL / TILE;

/// D'ou vient une texture.
#[derive(Clone)]
pub enum Source {
    /// Un fichier PNG d'un mod.
    Paquet(Arc<Pack>, String),
    /// Des pixels deja prets, une tuile.
    #[cfg(test)]
    Pixels(Arc<Vec<u8>>),
}

impl Source {
    fn pixels(&self) -> Result<Vec<u8>, String> {
        match self {
            Source::Paquet(p, file) => p.file(file).ok_or_else(|| "fichier absent".to_string()).and_then(crate::mods::tile_pixels),
            #[cfg(test)]
            Source::Pixels(px) => Ok(px.to_vec()),
        }
    }
}

/// Une image prete pour la carte graphique : sa page, son coin (en pixels de l'atlas du jeu), ses niveaux de detail et
/// ceux de son relief.
pub struct Envoi {
    pub page: usize,
    pub x: usize,
    pub y: usize,
    pub niveaux: Vec<Vec<u8>>,
    pub relief: Vec<Vec<u8>>,
}

/// Les cases d'une meme taille (`cote` tuiles de cote).
struct Bassin {
    cote: usize,
    /// La tuile du coin de chaque case libre ; la prochaine est la derniere.
    libres: Vec<u16>,
    /// Ce qui est dans l'atlas : sa case, et le dernier monde ou l'on s'en est servi.
    pris: HashMap<u32, (u16, u32)>,
    /// Les occupants d'avant le monde du moment : leurs cases se reprennent.
    anciens: Vec<u32>,
}

impl Bassin {
    fn new(cote: usize) -> Bassin {
        Bassin { cote, libres: Vec::new(), pris: HashMap::new(), anciens: Vec::new() }
    }

    fn ouvrir(&mut self, page: usize) {
        let par_rangee = 32 / self.cote;
        for k in (0..par_rangee * par_rangee).rev() {
            let (cx, cy) = (k % par_rangee * self.cote, k / par_rangee * self.cote);
            self.libres.push((page * 1024 + cy * 32 + cx) as u16);
        }
    }
}

struct Etat {
    tuiles: Bassin,
    modeles: Bassin,
    /// Les pages deja ouvertes a un bassin.
    pages: usize,
    monde: u32,
    envois: Vec<Envoi>,
}

impl Etat {
    fn new() -> Etat {
        Etat { tuiles: Bassin::new(1), modeles: Bassin::new(MODELE), pages: 0, monde: 0, envois: Vec::new() }
    }

    /// La case de `cle` et si elle vient d'etre donnee ; None si tout est pris par ce qu'on voit.
    fn case(&mut self, modele: bool, cle: u32) -> Option<(u16, bool)> {
        let monde = self.monde;
        let b = if modele { &mut self.modeles } else { &mut self.tuiles };
        if let Some(p) = b.pris.get_mut(&cle) {
            p.1 = monde;
            return Some((p.0, false));
        }
        // Une case libre ; sinon, celle d'un monde quitte ; sinon, une page de plus.
        let mut libre = b.libres.pop();
        while libre.is_none() {
            let Some(a) = b.anciens.pop() else { break };
            if b.pris.get(&a).is_some_and(|p| p.1 != monde) {
                libre = b.pris.remove(&a).map(|p| p.0);
            }
        }
        if libre.is_none() {
            let page = if self.pages == 0 { PREMIERE } else { PAGES_LIBRES.start + self.pages - 1 };
            if page < PAGES_LIBRES.end {
                self.pages += 1;
                b.ouvrir(page);
                libre = b.libres.pop();
            }
        }
        let case = libre?;
        b.pris.insert(cle, (case, monde));
        Some((case, true))
    }
}

static ETAT: Mutex<Option<Etat>> = Mutex::new(None);
static SOURCES: RwLock<Option<HashMap<Tile, Source>>> = RwLock::new(None);
/// Change quand une case peut avoir change d'occupant : chaque fil oublie alors ce qu'il avait retenu.
static EDITION: AtomicU32 = AtomicU32::new(0);
static PLEINE: AtomicBool = AtomicBool::new(false);

thread_local! {
    /// Les places deja demandees par ce fil, et l'edition ou il les a lues.
    static VUES: RefCell<(u32, shared::util::TableRapide<Tile, u16>)> = RefCell::new((u32::MAX, Default::default()));
}

fn etat<R>(f: impl FnOnce(&mut Etat) -> R) -> R {
    #[cfg(test)]
    if !tests::A_PART.with(|a| a.get()) {
        // Un essai qui dessine en passant ne remplit pas les pages de ceux qui les comptent.
        static AILLEURS: Mutex<Option<Etat>> = Mutex::new(None);
        return f(AILLEURS.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(Etat::new));
    }
    let mut e = ETAT.lock().unwrap_or_else(|e| e.into_inner());
    f(e.get_or_insert_with(Etat::new))
}

/// Une texture du jeu d'origine, a sa place pour toujours ?
pub fn fixe(tile: Tile) -> bool {
    (tile as usize) < PAGES * 1024 && tile as usize / 1024 != PREMIERE
}

/// La place d'une texture dans l'atlas : elle-meme pour celles du jeu ; une case, remplie au besoin, pour les autres.
#[inline]
pub fn place(tile: Tile) -> u16 {
    if fixe(tile) {
        tile as u16
    } else {
        a_la_demande(tile)
    }
}

fn a_la_demande(tile: Tile) -> u16 {
    let edition = EDITION.load(Ordering::Acquire);
    VUES.with(|v| {
        let mut v = v.borrow_mut();
        if v.0 != edition {
            v.0 = edition;
            v.1.clear();
        }
        if let Some(p) = v.1.get(&tile) {
            return *p;
        }
        // Les pixels se lisent sous le verrou : un autre fil qui demande la meme texture attend qu'elle soit prete.
        let p = etat(|e| {
            let (case, neuve) = e.case(false, tile)?;
            if neuve {
                let px = pixels(tile);
                e.envois.push(envoi(case, &px, TILE));
            }
            Some(case)
        });
        match p {
            Some(p) => {
                v.1.insert(tile, p);
                p
            }
            None => {
                PLEINE.store(true, Ordering::Release);
                shared::blocks::t::WHITE as u16
            }
        }
    })
}

/// Les pixels d'une texture a la demande ; un damier rose et noir si elle manque.
pub fn pixels(tile: Tile) -> Vec<u8> {
    let source = SOURCES.read().ok().and_then(|s| s.as_ref().and_then(|s| s.get(&tile).cloned()));
    match source.map(|s| s.pixels()) {
        Some(Ok(px)) => return px,
        Some(Err(e)) => eprintln!("texture {tile} : {e}"),
        None => {}
    }
    // Une texture de pays du jeu : elle se dessine.
    if let Some(px) = crate::pixel_pays::pixels(tile) {
        return px;
    }
    (0..TILE * TILE).flat_map(|i| if (i % TILE / 8 + i / TILE / 8) % 2 == 0 { [255, 0, 220, 255] } else { [0, 0, 0, 255] }).collect()
}

fn envoi(case: u16, px: &[u8], cote: usize) -> Envoi {
    let t = case as usize;
    let k = crate::texres::scale();
    Envoi {
        page: t / 1024,
        x: t % 32 * TILE,
        y: t % 1024 / 32 * TILE,
        niveaux: crate::gfx::niveaux(crate::texres::upscale(px, cote, cote, k), cote * k, TILE * k),
        relief: if cote == TILE { crate::gfx::niveaux(crate::texres::lum_relief(px), cote, TILE) } else { Vec::new() },
    }
}

/// La case (256 pixels) de la texture du modele d'une creature : (page, x, y), et si elle est a peindre (`peindre`).
pub fn modele(creature: u32) -> Option<((usize, usize, usize), bool)> {
    let (case, neuve) = etat(|e| e.case(true, creature)).or_else(|| {
        PLEINE.store(true, Ordering::Release);
        None
    })?;
    let t = case as usize;
    Some(((t / 1024, t % 32 * TILE, t % 1024 / 32 * TILE), neuve))
}

/// Remplit la case du modele d'une creature.
pub fn peindre(creature: u32, px: &[u8]) {
    etat(|e| {
        if let Some((case, _)) = e.modeles.pris.get(&creature).copied() {
            let envoi = envoi(case, px, crate::models::CELL);
            e.envois.push(envoi);
        }
    });
}

/// Les textures de la partie. Celles d'une partie d'avant sont oubliees.
pub fn sources(s: HashMap<Tile, Source>) {
    if let Ok(mut l) = SOURCES.write() {
        *l = Some(s);
    }
    etat(|e| *e = Etat::new());
    PLEINE.store(false, Ordering::Release);
    EDITION.fetch_add(1, Ordering::AcqRel);
}

/// Le joueur a change de monde : ce que l'ancien montrait laisse sa place a ce que le nouveau demandera.
pub fn nouveau_monde() {
    etat(|e| {
        e.monde = e.monde.wrapping_add(1);
        for b in [&mut e.tuiles, &mut e.modeles] {
            b.anciens = b.pris.keys().copied().collect();
        }
    });
    PLEINE.store(false, Ordering::Release);
    EDITION.fetch_add(1, Ordering::AcqRel);
}

/// L'atlas est plein : il faut oublier ce qu'on ne voit plus (`nouveau_monde`) et refaire les maillages.
/// Une fois toutes les dix secondes au plus : tout refaire coute cher.
pub fn pleine() -> bool {
    static DERNIERE: std::sync::Mutex<Option<std::time::Instant>> = std::sync::Mutex::new(None);
    if !PLEINE.load(Ordering::Acquire) {
        return false;
    }
    let mut d = DERNIERE.lock().unwrap_or_else(|e| e.into_inner());
    if d.is_some_and(|t| t.elapsed().as_secs() < 10) {
        return false;
    }
    *d = Some(std::time::Instant::now());
    true
}

/// Ce qui doit rejoindre la carte graphique avant l'image.
pub fn prendre() -> Vec<Envoi> {
    etat(|e| std::mem::take(&mut e.envois))
}

/// Les pages que l'atlas de la carte doit avoir pour tout porter.
pub fn couches() -> usize {
    etat(|e| if e.pages <= 1 { 0 } else { PAGES_LIBRES.start + e.pages - 1 })
}

/// La couleur moyenne d'une texture a la demande (les cartes).
pub fn moyenne(tile: Tile) -> Option<[u8; 3]> {
    if fixe(tile) {
        return FIXES.read().ok().and_then(|l| l.get(tile as usize).copied().flatten());
    }
    teinte_de(&pixels(tile))
}
/// La couleur moyenne de chaque texture du jeu d'origine : celles-la vivent dans l'image de l'atlas, pas ici.
static FIXES: RwLock<Vec<Option<[u8; 3]>>> = RwLock::new(Vec::new());
/// L'image de l'atlas vient de changer : ses couleurs aussi.
pub fn retenir_les_couleurs(img: &crate::atlas::Img) {
    let mut px = Vec::with_capacity(TILE * TILE * 4);
    let l = (0..PAGES * 1024).map(|t| {
        px.clear();
        for y in 0..TILE {
            let i = ((t / 32 * TILE + y) * 32 * TILE + t % 32 * TILE) * 4;
            px.extend_from_slice(img.0.get(i..i + TILE * 4).unwrap_or(&[]));
        }
        teinte_de(&px)
    }).collect();
    if let Ok(mut f) = FIXES.write() {
        *f = l;
    }
}
fn teinte_de(px: &[u8]) -> Option<[u8; 3]> {
    let (mut s, mut n) = ([0u64; 3], 0u64);
    for p in px.chunks_exact(4).filter(|p| p[3] > 40) {
        for k in 0..3 {
            s[k] += p[k] as u64;
        }
        n += 1;
    }
    (n > 0).then(|| s.map(|s| (s / n) as u8))
}

/// Pour les essais des autres fichiers : l'atlas a soi, remis a neuf.
#[cfg(test)]
pub(crate) fn essai() -> std::sync::MutexGuard<'static, ()> {
    let g = tests::seul();
    sources(Default::default());
    g
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// L'atlas est le meme pour tout le programme : ces essais passent l'un apres l'autre.
    static SEUL: Mutex<()> = Mutex::new(());
    thread_local! {
        /// Cet essai a les pages pour lui.
        pub(crate) static A_PART: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    }
    pub(crate) fn seul() -> std::sync::MutexGuard<'static, ()> {
        A_PART.with(|a| a.set(true));
        SEUL.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn unie(c: [u8; 4]) -> Source {
        Source::Pixels(Arc::new(c.repeat(TILE * TILE)))
    }

    #[test]
    fn les_textures_du_jeu_gardent_leur_place() {
        for t in (0..1024).chain(2048..PAGES as Tile * 1024) {
            assert_eq!(place(t) as Tile, t);
        }
        // Aucune texture du jeu n'est sur la page ouverte aux autres.
        for b in shared::blocks::base_ids().filter(|b| !shared::mods::is_mod_block(*b)) {
            for f in 0..6 {
                let t = shared::blocks::tile(b, 0, f);
                assert!(fixe(t) || crate::pixel_pays::pixels(t).is_some(), "bloc {b}");
            }
        }
    }

    #[test]
    fn une_texture_n_entre_que_si_on_la_voit() {
        let _seul = seul();
        let n = 100_000;
        let debut = shared::registre::PAYS;
        sources((0..n).map(|k| (debut + k, unie([k as u8, (k >> 8) as u8, 7, 255]))).collect());
        assert!(prendre().is_empty() && couches() == 0);
        let a = place(debut + 99_999);
        assert_eq!(place(debut + 99_999), a);
        let envois = prendre();
        assert_eq!(envois.len(), 1, "une seule des cent mille");
        assert_eq!((envois[0].page, &envois[0].niveaux[0][..4]), (1, &[(99_999 & 255) as u8, (99_999 >> 8 & 255) as u8, 7, 255][..]));
        // Un monde qui montre deux mille textures, puis un autre, puis cent autres : l'atlas ne grandit pas.
        for monde in 0..100 {
            nouveau_monde();
            let places: std::collections::HashSet<u16> = (0..1000).map(|k| place(debut + (monde * 1000 + k) % n)).collect();
            assert_eq!(places.len(), 1000, "chacune sa case");
            prendre();
        }
        assert!(couches() <= PAGES_LIBRES.start + 1, "{} pages", couches());
        // Une case reprise a bien de nouveaux pixels.
        nouveau_monde();
        place(debut + 5);
        assert_eq!(&prendre()[0].niveaux[0][..4], &[5, 0, 7, 255]);
        sources(HashMap::new());
    }

    #[test]
    fn plein_l_atlas_le_dit_et_repart() {
        let _seul = seul();
        let debut = shared::registre::PAYS;
        sources(HashMap::new());
        etat(|e| {
            for k in 0..CASES as u32 {
                assert!(e.case(false, debut + k).is_some());
            }
            assert!(e.case(false, debut + CASES as u32).is_none());
        });
        assert_eq!(couches(), 32);
        place(debut + CASES as u32);
        assert!(pleine());
        nouveau_monde();
        assert!(!pleine());
        assert_ne!(place(debut + CASES as u32), shared::blocks::t::WHITE as u16);
        sources(HashMap::new());
    }
}
