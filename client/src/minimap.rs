//! La mini-carte et la carte (touche M) : ce que l'on a parcouru, vu du ciel. Chaque chunk charge pres du joueur est relu peu a peu, une
//! couleur par bloc, ombree par le relief ; le tout se garde par regions de 512 blocs dans `cartes/<monde>/<terre>/`, ecrites par un
//! fil a part. A l'ecran, des tuiles de 256 points, a six grossissements, dans la page des images (`Gfx::write_photo`).
//! Sous terre, la mini-carte montre la grotte ; elle ne se garde pas. Les reperes (B) se voient sur les deux cartes et dans le monde.
use crate::lettres::Icone;
use crate::menu::{coupe, type_into, W};
use crate::theme::*;
use crate::ui::Ui;
use crate::{App, Input, Screen, Shell};
use shared::terre::{self, Terre};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::mpsc;
use winit::keyboard::KeyCode;

/// Le cote d'une region, en blocs, et celui de son apercu (un point pour huit blocs).
const REG: usize = 512;
const AP: usize = 64;
/// Le cote d'une tuile, en points, et le plus grand grossissement (un point vaut 2^5 blocs).
const TUILE: usize = 256;
const LOIN: u8 = 5;
/// Les tuiles que tient la page des images, rang par rang.
const RANG: usize = crate::shashin::SIDE as usize / TUILE;
/// Les regions gardees en entier en memoire (un demi-megaoctet chacune).
const EN_MEMOIRE: usize = 72;
/// Les couches : le ciel (gardee), la grotte.
const CIEL: u8 = 0;
const GROTTE: u8 = 1;
/// Les points par bloc que la carte permet, en points de l'interface.
const ZOOM: std::ops::RangeInclusive<f32> = 0.024..=6.0;
const COULEURS: [u32; 8] = [0x2f8df5, 0xf0963c, 0x3fcf8e, 0xe8574c, 0xb47cf5, 0xf56fb8, 0x4fd6dc, 0xf2f5fa];

type Cle = (u8, i32, i32);

struct Region {
    /// Une couleur par bloc (5, 6 et 5 bits), 0 : jamais vu. None : seulement sur le disque.
    px: Option<Box<[u16]>>,
    apercu: Box<[u16]>,
    sale: bool,
    demandee: bool,
    /// La derniere image ou elle a servi.
    vue: u32,
}
impl Region {
    fn neuve() -> Region {
        Region { px: Some(vec![0; REG * REG].into()), apercu: vec![0; AP * AP].into(), sale: false, demandee: false, vue: 0 }
    }
}

struct Tuile {
    place: usize,
    vue: u32,
    sale: bool,
}

/// Un point garde par le joueur.
#[derive(Clone, Debug, PartialEq)]
pub struct Repere {
    pub pos: [i32; 3],
    pub dim: Terre,
    pub couleur: u8,
    pub montre: bool,
    pub nom: String,
}

enum Ordre {
    Ouvrir(PathBuf),
    Lire(PathBuf, i32, i32),
    Ecrire(PathBuf, Vec<u16>),
}
enum Fait {
    Ouvert(PathBuf, Vec<(i32, i32, Vec<u16>)>),
    Lu(PathBuf, i32, i32, Option<Vec<u16>>),
}

/// La carte ouverte en grand.
pub struct Plan {
    /// Le milieu de la vue (blocs du monde) et les points d'interface par bloc.
    centre: (f64, f64),
    zoom: f32,
    prise: Option<((f32, f32), bool)>,
    /// Le repere que l'on renomme.
    nomme: Option<usize>,
    defile: f32,
}

#[derive(Default)]
pub struct Carto {
    ou: Option<(String, Terre)>,
    dossier: PathBuf,
    regions: HashMap<Cle, Region>,
    /// Le dossier est lu : l'on sait quelles regions existent deja.
    pret: bool,
    tuiles: HashMap<(u8, u8, i32, i32), Tuile>,
    image: u32,
    envois: Vec<[u32; 4]>,
    octets: Vec<Vec<u8>>,
    /// Quand chaque chunk a ete lu pour la derniere fois.
    lus: HashMap<Cle, f32>,
    tour: usize,
    anneaux: Vec<(i32, i32)>,
    plafond: i32,
    couche: u8,
    garde: f32,
    fil: Option<(mpsc::Sender<Ordre>, mpsc::Receiver<Fait>, std::thread::JoinHandle<()>)>,
    pub reperes: Vec<Repere>,
    reperes_ou: String,
    /// Le lieu de la mort que l'on a deja revu.
    mort_vue: Option<[i32; 4]>,
    pub plan: Option<Plan>,
    /// La page des images sert a un autre ecran.
    pub cachee: bool,
}

fn c565(c: [u8; 3]) -> u16 {
    let v = (c[0] as u16 >> 3) << 11 | (c[1] as u16 >> 2) << 5 | c[2] as u16 >> 3;
    v.max(1)
}
fn rvb(v: u16) -> [u32; 3] {
    let (r, g, b) = ((v >> 11) as u32, (v >> 5 & 63) as u32, (v & 31) as u32);
    [r << 3 | r >> 2, g << 2 | g >> 4, b << 3 | b >> 2]
}
/// La moyenne des points vus d'un carre de `f` points.
fn moyenne(px: &[u16], cote: usize, x: usize, y: usize, f: usize) -> u16 {
    if f == 1 {
        return px[y * cote + x];
    }
    let (mut s, mut n) = ([0u32; 3], 0);
    for l in y..y + f {
        for v in &px[l * cote + x..l * cote + x + f] {
            if *v != 0 {
                let c = rvb(*v);
                n += 1;
                for k in 0..3 {
                    s[k] += c[k];
                }
            }
        }
    }
    if n == 0 { 0 } else { c565(s.map(|v| (v / n) as u8)) }
}
fn couleur(k: u8) -> Coul {
    let v = COULEURS[k as usize % COULEURS.len()];
    [16, 8, 0].map(|d| (v >> d & 255) as f32 / 255.0).into_iter().chain([1.0]).collect::<Vec<_>>().try_into().unwrap_or([1.0; 4])
}

const ENTETE: &[u8; 4] = b"EPC1";
fn fichier(x: i32, z: i32) -> String {
    format!("r.{x}.{z}.bin")
}
fn ecrire(p: &std::path::Path, px: &[u16]) {
    if let Some(d) = p.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    let brut: Vec<u8> = px.iter().flat_map(|v| v.to_le_bytes()).collect();
    let mut out = ENTETE.to_vec();
    out.extend(miniz_oxide::deflate::compress_to_vec(&brut, 6));
    let tmp = p.with_extension("part");
    if std::fs::write(&tmp, out).is_ok() {
        let _ = std::fs::rename(&tmp, p);
    }
}
fn lire(p: &std::path::Path) -> Option<Vec<u16>> {
    let b = std::fs::read(p).ok()?;
    let brut = miniz_oxide::inflate::decompress_to_vec_with_limit(b.strip_prefix(ENTETE.as_slice())?, REG * REG * 2).ok()?;
    (brut.len() == REG * REG * 2).then(|| brut.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect())
}
fn reduire(px: &[u16]) -> Vec<u16> {
    (0..AP * AP).map(|i| moyenne(px, REG, i % AP * 8, i / AP * 8, 8)).collect()
}

fn travailler(ordres: mpsc::Receiver<Ordre>, faits: mpsc::Sender<Fait>) {
    // Les apercus de chaque dossier ouvert, tenus a jour a chaque ecriture.
    let apercus = |d: &std::path::Path| -> HashMap<(i32, i32), Vec<u16>> {
        let Ok(b) = std::fs::read(d.join("apercus.bin")) else { return HashMap::new() };
        let Some(Ok(b)) = b.strip_prefix(ENTETE.as_slice()).map(|b| miniz_oxide::inflate::decompress_to_vec_with_limit(b, 1 << 30)) else { return HashMap::new() };
        let e = |c: &[u8]| i32::from_le_bytes([c[0], c[1], c[2], c[3]]);
        b.chunks_exact(8 + AP * AP * 2).map(|c| ((e(&c[0..4]), e(&c[4..8])), c[8..].chunks_exact(2).map(|v| u16::from_le_bytes([v[0], v[1]])).collect())).collect()
    };
    let mut tenus: HashMap<PathBuf, (HashMap<(i32, i32), Vec<u16>>, bool)> = HashMap::new();
    let garder = |tenus: &mut HashMap<PathBuf, (HashMap<(i32, i32), Vec<u16>>, bool)>| {
        for (d, (a, sale)) in tenus.iter_mut().filter(|(_, (_, s))| *s) {
            let mut b = Vec::with_capacity(a.len() * (8 + AP * AP * 2));
            for ((x, z), px) in a.iter() {
                b.extend(x.to_le_bytes());
                b.extend(z.to_le_bytes());
                b.extend(px.iter().flat_map(|v| v.to_le_bytes()));
            }
            let mut out = ENTETE.to_vec();
            out.extend(miniz_oxide::deflate::compress_to_vec(&b, 6));
            let tmp = d.join("apercus.part");
            if std::fs::write(&tmp, out).is_ok() {
                let _ = std::fs::rename(&tmp, d.join("apercus.bin"));
            }
            *sale = false;
        }
    };
    loop {
        // Plus rien a faire pour l'instant : les apercus changes s'ecrivent.
        let o = match ordres.try_recv() {
            Ok(o) => o,
            Err(mpsc::TryRecvError::Empty) => {
                garder(&mut tenus);
                match ordres.recv() {
                    Ok(o) => o,
                    Err(_) => break,
                }
            }
            Err(_) => break,
        };
        match o {
            Ordre::Ouvrir(d) => {
                let mut a = apercus(&d);
                let mut sale = false;
                for f in std::fs::read_dir(&d).into_iter().flatten().flatten() {
                    let nom = f.file_name().to_string_lossy().into_owned();
                    let Some(k) = nom.strip_prefix("r.").and_then(|n| n.strip_suffix(".bin")).and_then(|n| n.split_once('.')).and_then(|(x, z)| Some((x.parse().ok()?, z.parse().ok()?))) else { continue };
                    if let std::collections::hash_map::Entry::Vacant(v) = a.entry(k) {
                        if let Some(px) = lire(&f.path()) {
                            v.insert(reduire(&px));
                            sale = true;
                        }
                    }
                }
                let liste = a.iter().map(|((x, z), px)| (*x, *z, px.clone())).collect();
                tenus.insert(d.clone(), (a, sale));
                if faits.send(Fait::Ouvert(d, liste)).is_err() {
                    break;
                }
            }
            Ordre::Lire(d, x, z) => {
                let px = lire(&d.join(fichier(x, z)));
                if faits.send(Fait::Lu(d, x, z, px)).is_err() {
                    break;
                }
            }
            Ordre::Ecrire(p, px) => {
                ecrire(&p, &px);
                let k = p.file_name().and_then(|n| n.to_str()).and_then(|n| n.strip_prefix("r.")?.strip_suffix(".bin")?.split_once('.')).and_then(|(x, z)| Some((x.parse().ok()?, z.parse().ok()?)));
                if let (Some(k), Some((a, sale))) = (k, p.parent().and_then(|d| tenus.get_mut(d))) {
                    a.insert(k, reduire(&px));
                    *sale = true;
                }
            }
        }
    }
    garder(&mut tenus);
}

impl Repere {
    fn ligne(&self) -> String {
        format!("{} {} {} {} {} {} {}\n", self.pos[0], self.pos[1], self.pos[2], self.dim, self.couleur, self.montre as u8, self.nom.replace('\n', " "))
    }
    fn lire(l: &str) -> Option<Repere> {
        let mut m = l.splitn(7, ' ');
        let mut n = || m.next()?.parse::<i64>().ok();
        let (x, y, z, dim, couleur, montre) = (n()?, n()?, n()?, n()?, n()?, n()?);
        Some(Repere { pos: [x as i32, y as i32, z as i32], dim: dim as Terre, couleur: couleur as u8, montre: montre != 0, nom: m.next()?.trim_end().to_string() })
    }
}

fn racine(place: &str) -> PathBuf {
    PathBuf::from("cartes").join(crate::ext_monde::clean_name(place))
}

impl Drop for Carto {
    fn drop(&mut self) {
        self.garder();
        if let Some((tx, _, fil)) = self.fil.take() {
            drop(tx);
            let _ = fil.join();
        }
    }
}

impl Carto {
    fn dire(&mut self, o: Ordre) {
        let (tx, _, _) = self.fil.get_or_insert_with(|| {
            let ((tx, ordres), (faits, rx)) = (mpsc::channel(), mpsc::channel());
            let f = std::thread::Builder::new().name("carte".into()).spawn(move || travailler(ordres, faits)).expect("fil de la carte");
            (tx, rx, f)
        });
        let _ = tx.send(o);
    }

    /// Envoie au disque les regions changees.
    fn garder(&mut self) {
        let d = self.dossier.clone();
        let v: Vec<_> = self.regions.iter_mut().filter(|(k, r)| k.0 == CIEL && r.sale).filter_map(|(k, r)| { r.sale = false; Some((*k, r.px.as_ref()?.to_vec())) }).collect();
        for ((_, x, z), px) in v {
            self.dire(Ordre::Ecrire(d.join(fichier(x, z)), px));
        }
    }

    /// Change de monde ou de partie.
    fn entrer(&mut self, place: &str, dim: Terre) {
        if self.ou.as_ref().is_some_and(|(p, d)| p == place && *d == dim) {
            return;
        }
        self.garder();
        self.regions.clear();
        self.tuiles.clear();
        self.lus.clear();
        self.pret = false;
        self.ou = Some((place.to_string(), dim));
        self.dossier = racine(place).join(dim.to_string());
        self.dire(Ordre::Ouvrir(self.dossier.clone()));
        if self.reperes_ou != place {
            self.reperes_ou = place.to_string();
            self.reperes.clear();
            self.mort_vue = None;
            let t = std::fs::read_to_string(racine(place).join("reperes.txt")).ok().or_else(|| anciens(place)).unwrap_or_default();
            for l in t.lines() {
                match l.strip_prefix("mort ") {
                    Some(m) => self.mort_vue = m.split(' ').map(|v| v.parse().ok()).collect::<Option<Vec<i32>>>().and_then(|v| v.try_into().ok()),
                    None => self.reperes.extend(Repere::lire(l)),
                }
            }
        }
    }

    fn garder_reperes(&self) {
        let d = racine(&self.reperes_ou);
        let mut t: String = self.reperes.iter().map(Repere::ligne).collect();
        if let Some([x, y, z, m]) = self.mort_vue {
            t += &format!("mort {x} {y} {z} {m}\n");
        }
        let _ = std::fs::create_dir_all(&d);
        let tmp = d.join("reperes.part");
        if std::fs::write(&tmp, t).is_ok() {
            let _ = std::fs::rename(&tmp, d.join("reperes.txt"));
        }
    }

    fn recevoir(&mut self) {
        let faits: Vec<Fait> = self.fil.as_ref().map_or(Vec::new(), |f| f.1.try_iter().collect());
        for f in faits {
            match f {
                Fait::Ouvert(d, l) if d == self.dossier => {
                    self.pret = true;
                    for (x, z, a) in l {
                        self.regions.entry((CIEL, x, z)).or_insert(Region { px: None, apercu: a.into(), sale: false, demandee: false, vue: 0 });
                    }
                    self.tuiles.retain(|_, t| { t.sale = true; true });
                }
                Fait::Lu(d, x, z, px) if d == self.dossier => {
                    if let Some(r) = self.regions.get_mut(&(CIEL, x, z)).filter(|r| r.px.is_none()) {
                        // Un fichier abime repart de rien.
                        r.px = Some(px.unwrap_or_else(|| vec![0; REG * REG]).into());
                        r.demandee = false;
                        r.vue = self.image;
                    }
                }
                _ => {}
            }
        }
    }

    /// La region prete a servir ; sinon elle est demandee au disque, ou creee si `neuve`.
    fn region(&mut self, k: Cle, neuve: bool) -> bool {
        let image = self.image;
        if !self.regions.contains_key(&k) {
            if !neuve || (k.0 == CIEL && !self.pret) {
                return false;
            }
            self.regions.insert(k, Region::neuve());
        }
        let Some(r) = self.regions.get_mut(&k) else { return false };
        r.vue = image;
        if r.px.is_some() {
            return true;
        }
        if !std::mem::replace(&mut r.demandee, true) {
            self.dire(Ordre::Lire(self.dossier.clone(), k.1, k.2));
        }
        false
    }

    /// Range ce que l'on vient de lire d'un chunk.
    fn poser(&mut self, couche: u8, cx: i32, cz: i32, neuf: &[u16; 256]) {
        let k = (couche, cx >> 5, cz >> 5);
        let Some(r) = self.regions.get_mut(&k) else { return };
        let Some(px) = r.px.as_mut() else { return };
        let (x0, z0) = ((cx & 31) as usize * 16, (cz & 31) as usize * 16);
        let mut change = false;
        for l in 0..16 {
            let d = &mut px[(z0 + l) * REG + x0..][..16];
            if d != &neuf[l * 16..][..16] {
                d.copy_from_slice(&neuf[l * 16..][..16]);
                change = true;
            }
        }
        if !change {
            return;
        }
        r.sale = true;
        for (i, j) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
            r.apercu[(z0 / 8 + j) * AP + x0 / 8 + i] = moyenne(px, REG, x0 + i * 8, z0 + j * 8, 8);
        }
        for n in 0..=LOIN {
            if let Some(t) = self.tuiles.get_mut(&(couche, n, cx >> (4 + n), cz >> (4 + n))) {
                if n == 0 && !t.sale {
                    let (px0, pz0) = ((t.place % RANG * TUILE) as u32, (t.place / RANG * TUILE) as u32);
                    self.envois.push([px0 + (cx & 15) as u32 * 16, pz0 + (cz & 15) as u32 * 16, 16, 16]);
                    self.octets.push(neuf.iter().flat_map(|v| rgba(*v)).collect());
                } else {
                    t.sale = true;
                }
            }
        }
    }

    /// Les points d'une tuile ; None : rien n'y a ete vu (ou le disque ne l'a pas encore rendu).
    fn peinte(&mut self, (couche, n, tx, tz): (u8, u8, i32, i32)) -> Option<Vec<u16>> {
        let mut out = vec![0u16; TUILE * TUILE];
        let mut vu = false;
        if n == 0 {
            let k = (couche, tx >> 1, tz >> 1);
            if !self.region(k, false) {
                return None;
            }
            let px = self.regions.get(&k)?.px.as_ref()?;
            let (x0, z0) = ((tx & 1) as usize * TUILE, (tz & 1) as usize * TUILE);
            for l in 0..TUILE {
                out[l * TUILE..][..TUILE].copy_from_slice(&px[(z0 + l) * REG + x0..][..TUILE]);
            }
            return Some(out);
        }
        // Les regions que couvre la tuile, chacune dans un carre de `d` points.
        let cote = 1i32 << (n - 1);
        let d = TUILE / cote as usize;
        for j in 0..cote {
            for i in 0..cote {
                let k = (couche, tx * cote + i, tz * cote + j);
                // De pres, les vrais points ; de loin, ou en attendant le disque, l'apercu.
                let pleine = n <= 2 && self.region(k, false);
                let Some(r) = self.regions.get(&k) else { continue };
                vu = true;
                let (src, c): (&[u16], usize) = match &r.px {
                    Some(px) if pleine => (px, REG),
                    _ => (&r.apercu, AP),
                };
                for y in 0..d {
                    for x in 0..d {
                        let v = if c >= d { moyenne(src, c, x * (c / d), y * (c / d), c / d) } else { src[y * c / d * c + x * c / d] };
                        out[(j as usize * d + y) * TUILE + i as usize * d + x] = v;
                    }
                }
            }
        }
        vu.then_some(out)
    }

    /// La place d'une tuile dans la page ; `reste` : combien l'on peut encore en peindre a cette image.
    fn tuile(&mut self, k: (u8, u8, i32, i32), reste: &mut u32) -> Option<usize> {
        let image = self.image;
        if let Some(t) = self.tuiles.get_mut(&k) {
            t.vue = image;
            // Changee : la derniere image sert encore, si l'on n'a plus le temps de la repeindre.
            if !t.sale || *reste == 0 {
                return Some(t.place);
            }
        } else if *reste == 0 {
            return None;
        }
        let deja = self.tuiles.get(&k).map(|t| t.place);
        let Some(px) = self.peinte(k) else {
            return deja;
        };
        *reste -= 1;
        let place = match deja {
            Some(p) => p,
            None if self.tuiles.len() < RANG * RANG => {
                let prises: HashSet<usize> = self.tuiles.values().map(|t| t.place).collect();
                (0..RANG * RANG).find(|p| !prises.contains(p))?
            }
            None => {
                let vieille = self.tuiles.iter().filter(|(_, t)| t.vue != image).min_by_key(|(_, t)| t.vue).map(|(k, _)| *k)?;
                self.tuiles.remove(&vieille)?.place
            }
        };
        // Une region encore sur le disque se repeindra a son arrivee.
        let attend = k.1 <= 2 && k.1 > 0 && {
            let c = 1i32 << (k.1 - 1);
            (0..c * c).any(|i| self.regions.get(&(k.0, k.2 * c + i % c, k.3 * c + i / c)).is_some_and(|r| r.px.is_none()))
        };
        self.tuiles.insert(k, Tuile { place, vue: image, sale: attend });
        self.envois.push([(place % RANG * TUILE) as u32, (place / RANG * TUILE) as u32, TUILE as u32, TUILE as u32]);
        self.octets.push(px.iter().flat_map(|v| rgba(*v)).collect());
        Some(place)
    }

    /// La carte dans ce cadre aux coins ronds : `centre` (blocs), `k` pixels par bloc.
    fn peindre(&mut self, ui: &mut Ui, [x, y, w, h]: [f32; 4], coin: f32, centre: (f64, f64), k: f32, s: f32, couche: u8) {
        let mut n = 0u8;
        while n < LOIN && k * ((1u32 << n) as f32) < 0.75 * s {
            n += 1;
        }
        let tb = (TUILE as i64) << n;
        let (mx, mz) = (centre.0 - (w / 2.0 / k) as f64, centre.1 - (h / 2.0 / k) as f64);
        let bandes = bandes([x, y, w, h], coin);
        let mut reste = 3;
        let (tx0, tz0) = ((mx / tb as f64).floor() as i32, (mz / tb as f64).floor() as i32);
        let (tx1, tz1) = (((mx + (w / k) as f64) / tb as f64).floor() as i32, ((mz + (h / k) as f64) / tb as f64).floor() as i32);
        // Un point de la page, et ce que l'on en retire pour ne jamais lire la tuile voisine.
        let (cote, e) = (1.0 / RANG as f32, 0.02 / crate::shashin::SIDE as f32);
        for tz in tz0..=tz1 {
            for tx in tx0..=tx1 {
                let Some(p) = self.tuile((couche, n, tx, tz), &mut reste) else { continue };
                let t = tb as f32 * k;
                let (ax, ay) = (x + ((tx as i64 * tb) as f64 - mx) as f32 * k, y + ((tz as i64 * tb) as f64 - mz) as f32 * k);
                let (u, v) = ((p % RANG) as f32 * cote, (p / RANG) as f32 * cote);
                for [bx, by, bw, bh] in &bandes {
                    let (x0, y0, x1, y1) = (ax.max(*bx), ay.max(*by), (ax + t).min(bx + bw), (ay + t).min(by + bh));
                    if x1 > x0 && y1 > y0 {
                        let f = |d: f32, a: f32| (a + (d / t) * cote).clamp(a + e, a + cote - e);
                        ui.photo(x0, y0, x1 - x0, y1 - y0, [f(x0 - ax, u), f(y0 - ay, v), f(x1 - ax, u), f(y1 - ay, v)]);
                    }
                }
            }
        }
    }

    /// Ce qui part vers la carte graphique : l'endroit de la page, et les points.
    pub fn envois(&mut self) -> Vec<([u32; 4], Vec<u8>)> {
        std::mem::take(&mut self.envois).into_iter().zip(std::mem::take(&mut self.octets)).collect()
    }
    /// La page des images a servi a autre chose : tout est a renvoyer.
    pub fn oublier(&mut self) {
        self.tuiles.clear();
        self.envois.clear();
        self.octets.clear();
    }

    /// Les regions que plus rien ne montre quittent la memoire, une fois ecrites.
    fn alleger(&mut self) {
        let pleines = self.regions.values().filter(|r| r.px.is_some()).count();
        if pleines <= EN_MEMOIRE {
            return;
        }
        self.garder();
        let mut v: Vec<(u32, Cle)> = self.regions.iter().filter(|(_, r)| r.px.is_some()).map(|(k, r)| (r.vue, *k)).collect();
        v.sort_unstable();
        for (_, k) in v.into_iter().take(pleines - EN_MEMOIRE * 3 / 4) {
            if k.0 == CIEL {
                if let Some(r) = self.regions.get_mut(&k) {
                    r.px = None;
                }
            } else {
                self.regions.remove(&k);
            }
        }
    }
}

fn rgba(v: u16) -> [u8; 4] {
    if v == 0 {
        return [0; 4];
    }
    let c = rvb(v);
    [c[0] as u8, c[1] as u8, c[2] as u8, 255]
}

/// Un cadre aux coins ronds, en bandes : une par point dans la hauteur des coins, et le reste d'un bloc.
fn bandes([x, y, w, h]: [f32; 4], r: f32) -> Vec<[f32; 4]> {
    let r = r.min(w / 2.0).min(h / 2.0).floor();
    let mut v = vec![[x, y + r, w, h - 2.0 * r]];
    for k in 0..r as usize {
        let d = r - k as f32 - 0.5;
        let e = r - (r * r - d * d).max(0.0).sqrt();
        v.push([x + e, y + k as f32, w - 2.0 * e, 1.0]);
        v.push([x + e, y + h - k as f32 - 1.0, w - 2.0 * e, 1.0]);
    }
    v
}

/// Les reperes qu'avait gardes l'ancienne extension « Mini-carte ».
fn anciens(place: &str) -> Option<String> {
    let t = std::fs::read_to_string(crate::ext_monde::ext_dir("mini-carte").join(format!("{}.txt", crate::ext_monde::clean_name(place)))).ok()?;
    Some(t.lines().filter_map(|l| l.strip_prefix("pp:")?.split_once('\t').map(|(_, v)| format!("{v}\n"))).collect())
}

/// Une fleche qui tourne avec le regard (degres).
fn fleche(ui: &mut Ui, x: f32, y: f32, k: f32, cap: f32, c: Coul) {
    let (sn, cs) = cap.to_radians().sin_cos();
    for (g, c) in [(1.4, voile(NUIT, 0.85)), (1.0, c)] {
        let p = [(0.0, -4.6), (3.4, 3.6), (0.0, 1.8), (-3.4, 3.6)].map(|(a, b): (f32, f32)| {
            let (a, b) = (a * k * g, (b + 0.4) * k * g - 0.4 * k);
            [x + a * cs - b * sn, y + a * sn + b * cs]
        });
        ui.quad4(p, [Ui::white(); 4], [c; 4]);
    }
}
fn point(ui: &mut Ui, x: f32, y: f32, r: f32, bord: f32, c: Coul) {
    ui.rond(x - r - bord, y - r - bord, 2.0 * (r + bord), 2.0 * (r + bord), r + bord, voile(NUIT, 0.85));
    ui.rond(x - r, y - r, 2.0 * r, 2.0 * r, r, c);
}
fn loin(d: f64) -> String {
    crate::carte::loin(d)
}

impl App {
    /// Le lieu de la derniere mort, tant qu'on n'y est pas retourne.
    fn mort_a_montrer(&self, c: &Carto) -> Option<[i32; 4]> {
        self.bearings.1.filter(|m| m[3] as Terre == self.dim && c.mort_vue != Some(*m))
    }

    /// Lit les chunks autour du joueur, un peu a chaque image, et les range sur la carte.
    fn relever_carte(&self, c: &mut Carto) {
        c.image += 1;
        c.entrer(&self.place, self.dim);
        c.recevoir();
        let now = self.clock;
        let grotte = self.map_cave();
        let plafond = terre::plafond(self.dim);
        let (couche, haut) = match grotte {
            Some(p) if !plafond => (GROTTE, Some(p)),
            p => (CIEL, p),
        };
        if couche != c.couche || (couche == GROTTE && (haut.unwrap_or(0) - c.plafond).abs() >= 2) {
            // Un autre etage de la grotte : tout y est a relire.
            c.lus.retain(|k, _| k.0 != GROTTE);
            (c.couche, c.plafond) = (couche, haut.unwrap_or(0));
        }
        if c.anneaux.is_empty() {
            let mut v: Vec<(i32, i32)> = (-32..=32).flat_map(|x| (-32..=32).map(move |z| (x, z))).collect();
            v.sort_by_key(|(x, z)| x * x + z * z);
            c.anneaux = v;
        }
        let (px, pz) = ((self.pos.x.floor() as i32) >> 4, (self.pos.z.floor() as i32) >> 4);
        let (ox, oz) = (self.origin[0] >> 4, self.origin[1] >> 4);
        let debut = std::time::Instant::now();
        let mut teintes = HashMap::new();
        let n = if couche == GROTTE { 300 } else { c.anneaux.len() };
        for _ in 0..400 {
            c.tour = (c.tour + 1) % n;
            let (dx, dz) = c.anneaux[c.tour];
            let (lx, lz) = (px + dx, pz + dz);
            if !self.world.chunks.contains_key(&(lx, lz)) {
                continue;
            }
            let k = (couche, lx + ox, lz + oz);
            let age = if dx * dx + dz * dz <= 9 { 2.0 } else { 45.0 };
            if c.lus.get(&k).is_some_and(|t| now - t < age && now >= *t) || !c.region((couche, k.1 >> 5, k.2 >> 5), true) {
                continue;
            }
            // Un chunk se lit parfois avant d'etre entier : la premiere fois, on y revient vite.
            let deja = c.lus.contains_key(&k);
            c.lus.insert(k, if deja { now } else { now - (age - 4.0).max(0.0) });
            let neuf = self.lire_chunk(lx, lz, haut, &mut teintes);
            c.poser(couche, k.1, k.2, &neuf);
            if debut.elapsed().as_micros() > 700 {
                break;
            }
        }
        if c.lus.len() > 20_000 {
            c.lus.retain(|_, t| now - *t < 60.0 && now >= *t);
        }
        if now - c.garde > 30.0 || now < c.garde {
            c.garde = now;
            c.garder();
            c.alleger();
        }
        // Revenu la ou l'on est mort : ce repere-la a servi.
        if let Some(m) = self.mort_a_montrer(c) {
            let p = self.abs(self.pos);
            if !self.dead() && (0..3).all(|i| (p[i] - m[i] as f64).abs() < 4.0) {
                c.mort_vue = Some(m);
                c.garder_reperes();
            }
        }
    }

    /// Les 256 couleurs d'un chunk, plus claires ou le terrain monte vers le sud, plus sombres ou il descend.
    fn lire_chunk(&self, cx: i32, cz: i32, cave: Option<i32>, teintes: &mut HashMap<(i32, i32), [[f32; 3]; 3]>) -> [u16; 256] {
        let mut out = [0u16; 256];
        for x in 0..16 {
            let mut nord = self.map_column(cx * 16 + x, cz * 16 - 1, cave, teintes).map(|c| c.1);
            for z in 0..16 {
                let Some((c, h)) = self.map_column(cx * 16 + x, cz * 16 + z, cave, teintes) else { continue };
                let k = match nord {
                    Some(n) if h > n => 1.12,
                    Some(n) if h < n => 0.84,
                    _ => 1.0,
                };
                nord = Some(h);
                out[(z * 16 + x) as usize] = c565(c.map(|v| (v as f32 * k).min(255.0) as u8));
            }
        }
        out
    }

    /// Ou l'on est, en une ligne : la latitude et la longitude sur la Terre, x y z ailleurs.
    fn ou_suis_je(&self, p: [f64; 3]) -> String {
        if terre::globe(self.dim) {
            let (la, lo) = shared::planete::globe::latlon_de(p[0], p[2]);
            return shared::planete::globe::ecrit(la, lo);
        }
        format!("{}  {}  {}", p[0].floor(), p[1].floor(), p[2].floor())
    }

    /// Les autres joueurs, les creatures hostiles, les reperes et le joueur, par-dessus la carte.
    #[allow(clippy::too_many_arguments)]
    fn dessus(&self, ui: &mut Ui, c: &Carto, r: [f32; 4], centre: (f64, f64), k: f32, s: f32, grande: bool) {
        let [x, y, w, h] = r;
        let ecran = |p: [f64; 3]| (x + w / 2.0 + ((p[0] - centre.0) * k as f64) as f32, y + h / 2.0 + ((p[2] - centre.1) * k as f64) as f32);
        let m = 4.0 * s;
        let dedans = |(a, b): (f32, f32)| a > x + m && a < x + w - m && b > y + m && b < y + h - m;
        for o in self.mobs.values().filter(|o| shared::mobs::hostile(o.kind) && o.shown.distance(self.pos) < 48.0) {
            let p = ecran(self.abs(o.shown));
            if dedans(p) {
                point(ui, p.0, p.1, 1.1 * s, 0.6 * s, ROUGE);
            }
        }
        for o in self.others.values().filter(|o| o.shown != glam::Vec3::ZERO) {
            let p = ecran(self.abs(o.shown));
            if dedans(p) {
                point(ui, p.0, p.1, 2.0 * s, 0.8 * s, VERT);
                if grande {
                    ui.gras((p.0 - Ui::large(&o.name, s, 1) / 2.0).floor(), p.1 + 4.0 * s, s, &o.name, TEXTE);
                }
            }
        }
        // Un repere trop loin se tient au bord, du bon cote.
        let mut repere = |p: [f64; 3], col: Coul, nom: &str, croix: bool| {
            let q = ecran(p);
            let (mut a, mut b) = q;
            if !dedans(q) {
                if grande {
                    return;
                }
                let (cx, cy) = (x + w / 2.0, y + h / 2.0);
                let (dx, dy) = (a - cx, b - cy);
                let f = ((w / 2.0 - m) / dx.abs().max(1e-3)).min((h / 2.0 - m) / dy.abs().max(1e-3));
                (a, b) = (cx + dx * f, cy + dy * f);
            }
            let g = if grande { 3.4 } else { 2.0 } * s;
            point(ui, a, b, g, s, col);
            if croix {
                let d = 1.5 * g;
                ui.icone(a - d / 2.0, b - d / 2.0, d, Icone::Croix, NUIT);
            }
            if grande && !nom.is_empty() {
                let l = Ui::large(nom, s, 1);
                ui.rond((a - l / 2.0 - 4.0 * s).floor(), b + g + 2.0 * s, l + 8.0 * s, 12.0 * s, 4.0 * s, voile(NUIT, 0.72));
                ui.gras((a - l / 2.0).floor(), b + g + 4.0 * s, s, nom, TEXTE);
            }
        };
        let au_milieu = |p: [i32; 3]| [p[0] as f64 + 0.5, p[1] as f64, p[2] as f64 + 0.5];
        for r in c.reperes.iter().filter(|r| r.montre && r.dim == self.dim) {
            repere(au_milieu(r.pos), couleur(r.couleur), &r.nom, false);
        }
        if let Some(m) = self.mort_a_montrer(c) {
            repere(au_milieu([m[0], m[1], m[2]]), TEXTE, &crate::langue::tr("Dernière mort"), true);
        }
        let p = ecran(self.abs(self.pos));
        if dedans(p) {
            fleche(ui, p.0, p.1, if grande { 1.5 } else { 1.0 } * s, crate::extensions::bearing(self.yaw), JAUNE);
        }
    }

    /// La mini-carte, en haut a droite ; rend la largeur et le bas de ce qu'elle prend.
    pub(crate) fn draw_minicarte(&self, ui: &mut Ui, s: f32, show: bool) -> (f32, f32) {
        let Ok(mut c) = self.carto.try_borrow_mut() else { return (0.0, 0.0) };
        if !self.joined {
            return (0.0, 0.0);
        }
        self.relever_carte(&mut c);
        if !show || !self.opts.minicarte || c.cachee || c.plan.is_some() {
            return (0.0, 0.0);
        }
        let cote = 76.0 * s;
        let r = [ui.w - cote - 6.0 * s, 6.0 * s, cote, cote];
        let [x, y, w, h] = r;
        let coin = 8.0 * s;
        ui.rond(x - s, y - s, w + 2.0 * s, h + 2.0 * s, coin + s, voile(NUIT, 0.8));
        let k = w / (2.0 * [64.0, 128.0, 256.0][self.opts.minicarte_portee.min(2) as usize]);
        let p = self.abs(self.pos);
        let (centre, couche) = ((p[0], p[2]), c.couche);
        c.peindre(ui, r, coin, centre, k, s, couche);
        self.dessus(ui, &c, r, centre, k, s, false);
        // Le nord : en haut, sauf sur la Terre, dont la grille tourne.
        let (sn, cs) = self.vrai_nord().to_radians().sin_cos();
        let b = (w / 2.0 - 6.0 * s) / sn.abs().max(cs.abs());
        let (nx, ny) = (x + w / 2.0 + sn * b, y + h / 2.0 - cs * b);
        ui.rond(nx - 5.0 * s, ny - 5.0 * s, 10.0 * s, 10.0 * s, 5.0 * s, voile(NUIT, 0.7));
        ui.gras((nx - Ui::large("N", s, 1) / 2.0).round(), (ny - 4.0 * s).round(), s, "N", TEXTE);
        let mut bas = y + h + 5.0 * s;
        if self.opts.minicarte_lieu {
            let t = self.ou_suis_je(p);
            let l = Ui::text_width(&t, s) + 10.0 * s;
            let lx = (x + w / 2.0 - l / 2.0).min(ui.w - 6.0 * s - l).floor();
            ui.rond(lx, bas - s, l, 12.0 * s, 6.0 * s, voile(NUIT, 0.62));
            ui.text(lx + 5.0 * s, bas + s, s, &t, TEXTE);
            bas += 14.0 * s;
        }
        (w + 12.0 * s, bas)
    }

    /// Les reperes dans le monde : une epingle, sa distance, et son nom quand on la regarde.
    pub(crate) fn draw_reperes(&self, ui: &mut Ui, s: f32) {
        let Ok(c) = self.carto.try_borrow() else { return };
        let Some(cam) = self.ext.borrow().io.cam.get().filter(|_| self.opts.minicarte && c.plan.is_none()) else { return };
        let p = self.abs(self.pos);
        let mort = self.mort_a_montrer(&c).map(|m| ([m[0], m[1], m[2]], TEXTE, crate::langue::tr("Dernière mort").to_string(), true));
        let mut l: Vec<(f64, f32, f32, Coul, String, bool)> = Vec::new();
        for (q, col, nom, croix) in c.reperes.iter().filter(|r| r.montre && r.dim == self.dim).map(|r| (r.pos, couleur(r.couleur), r.nom.clone(), false)).chain(mort) {
            let q = [q[0] as f64 + 0.5, q[1] as f64 + 2.4, q[2] as f64 + 0.5];
            let d = (0..3).map(|i| (q[i] - p[i]).powi(2)).sum::<f64>().sqrt();
            if let Some((x, y, _)) = self.ext_project(&cam, q, 1.0).filter(|(x, y, _)| d > 3.0 && *x > -20.0 && *x < ui.w + 20.0 && *y > -20.0 && *y < ui.h + 20.0) {
                l.push((d, x, y, col, nom, croix));
            }
        }
        l.sort_by(|a, b| b.0.total_cmp(&a.0));
        for (d, x, y, col, nom, croix) in l {
            let vise = (x - ui.w / 2.0).hypot(y - ui.h / 2.0) < 36.0 * s;
            let a = if vise { 1.0 } else { 0.75 };
            let g = 4.5 * s;
            // L'epingle : un rond et sa pointe.
            ui.quad4([[x - 2.6 * s, y - 3.4 * s], [x + 2.6 * s, y - 3.4 * s], [x, y + 2.0 * s], [x, y + 2.0 * s]], [Ui::white(); 4], [voile(NUIT, 0.85 * a); 4]);
            ui.rond(x - g - s, y - 6.0 * s - g - s, 2.0 * (g + s), 2.0 * (g + s), g + s, voile(NUIT, 0.85 * a));
            ui.rond(x - g, y - 6.0 * s - g, 2.0 * g, 2.0 * g, g, voile(col, a));
            if croix {
                ui.icone(x - 3.0 * s, y - 9.0 * s, 6.0 * s, Icone::Croix, voile(NUIT, a));
            }
            let t = if vise && !nom.is_empty() { format!("{nom}  {}", loin(d)) } else { loin(d) };
            let l = Ui::text_width(&t, s);
            ui.rond((x - l / 2.0 - 4.0 * s).floor(), y + 3.0 * s, l + 8.0 * s, 11.0 * s, 5.5 * s, voile(NUIT, 0.6 * a));
            ui.text((x - l / 2.0).floor(), y + 4.5 * s, s, &t, voile(TEXTE, a));
        }
    }

    /// Pose un repere la ou l'on est (touche B), ou a l'endroit montre sur la carte.
    pub(crate) fn poser_repere(&mut self, la: Option<[i32; 2]>) {
        let p = self.abs(self.pos);
        let (dim, place) = (self.dim, self.place.clone());
        let nom = {
            let mut c = self.carto.borrow_mut();
            c.entrer(&place, dim);
            let n = c.reperes.len();
            if n >= 500 {
                return;
            }
            let pos = la.map_or([p[0].floor() as i32, p[1].floor() as i32, p[2].floor() as i32], |[x, z]| [x, p[1].floor() as i32, z]);
            let nom = format!("{} {}", crate::langue::tr("Repère"), (1..).find(|k| !c.reperes.iter().any(|r| r.nom.ends_with(&format!(" {k}")))).unwrap_or(n + 1));
            c.reperes.push(Repere { pos, dim, couleur: (n % COULEURS.len()) as u8, montre: true, nom: nom.clone() });
            c.garder_reperes();
            nom
        };
        if la.is_none() {
            self.info = Some((nom, 2.0));
        }
        crate::audio::play("clic", 0.6);
    }

    /// Ouvre la grande carte, sur le joueur.
    pub(crate) fn ouvrir_plan(&mut self) {
        let p = self.abs(self.pos);
        self.carto.get_mut().plan = Some(Plan { centre: (p[0], p[2]), zoom: 1.0, prise: None, nomme: None, defile: 0.0 });
    }
}

/// L'ecran de la carte : le monde parcouru a gauche, les reperes a droite.
pub(crate) fn dessiner(sh: &mut Shell, wd: &mut W, inp: &Input, (w, h): (f32, f32), clin: bool) {
    let s = wd.s;
    let retour = crate::accueil::entete(wd, "Carte");
    let Some(g) = sh.game.as_mut() else { return };
    if retour || g.carto.borrow().plan.is_none() {
        g.carto.get_mut().plan = None;
        sh.screen = Screen::Game;
        return;
    }
    let ici = g.abs(g.pos);
    let (dim, globe) = (g.dim, terre::globe(g.dim));
    let barre = w - BARRE * s;
    let zone = [16.0 * s, crate::accueil::ENTETE * s, barre - 28.0 * s, h - crate::accueil::ENTETE * s - 14.0 * s];
    let [x, y, l, ht] = zone;
    let coin = 8.0 * s;
    wd.ui.rond(x, y, l, ht, coin, voile(NUIT, 0.92));

    // Les boutons de la carte passent avant elle.
    let c20 = 20.0 * s;
    let bx = x + l - c20 - 6.0 * s;
    let boutons: Vec<(Icone, &str, f32)> = [Some((Icone::Joueur, "Revenir au joueur")), globe.then_some((Icone::Globe, "Globe"))].into_iter().flatten().enumerate().map(|(k, (i, n))| (i, n, y + 6.0 * s + k as f32 * 24.0 * s)).collect();
    let sur_bouton = boutons.iter().any(|b| wd.over(bx, b.2, c20, c20));
    let sur = wd.over(x, y, l, ht) && !sur_bouton;
    let mut poser = None;
    {
        let mut c = g.carto.borrow_mut();
        let Some(mut p) = c.plan.take() else { return };
        let (ax, ay) = (wd.mouse.0 - x - l / 2.0, wd.mouse.1 - y - ht / 2.0);
        if sur && inp.scroll != 0.0 {
            // Le point sous la souris reste ou il est.
            let k0 = p.zoom * s;
            p.zoom = (p.zoom * 1.25f32.powf(inp.scroll.clamp(-8.0, 8.0))).clamp(*ZOOM.start(), *ZOOM.end());
            let k1 = p.zoom * s;
            p.centre.0 += (ax / k0 - ax / k1) as f64;
            p.centre.1 += (ay / k0 - ay / k1) as f64;
        }
        if wd.click && sur {
            p.prise = Some((wd.mouse, false));
        }
        if let Some((a, glisse)) = p.prise {
            let (dx, dy) = (wd.mouse.0 - a.0, wd.mouse.1 - a.1);
            if !wd.down {
                p.prise = None;
            } else if glisse || dx.hypot(dy) > 3.0 * s {
                p.centre.0 -= (dx / (p.zoom * s)) as f64;
                p.centre.1 -= (dy / (p.zoom * s)) as f64;
                p.prise = Some((wd.mouse, true));
            }
        }
        let k = p.zoom * s;
        let sous = (p.centre.0 + (ax / k) as f64, p.centre.1 + (ay / k) as f64);
        if sur && inp.rmb_click {
            poser = Some([sous.0.floor() as i32, sous.1.floor() as i32]);
        }
        c.peindre(wd.ui, zone, coin, p.centre, k, s, CIEL);
        let mark = wd.ui.v.len();
        let (centre, vise) = (p.centre, sur.then_some(sous));
        c.plan = Some(p);
        g.dessus(wd.ui, &c, zone, centre, k, s, true);
        wd.ui.rogner(mark, zone);
        // En bas : le lieu sous la souris, et l'echelle.
        if let Some(q) = vise {
            let t = if globe { g.ou_suis_je([q.0, 0.0, q.1]) } else { format!("{}  {}", q.0.floor(), q.1.floor()) };
            let tl = Ui::text_width(&t, s) + 12.0 * s;
            wd.ui.rond(x + 6.0 * s, y + ht - 20.0 * s, tl, 14.0 * s, 7.0 * s, voile(NUIT, 0.75));
            wd.ui.text(x + 12.0 * s, y + ht - 17.0 * s, s, &t, TEXTE);
        }
        let mut m = 1.0f64;
        while m as f32 * k < 40.0 * s {
            m *= if (m.log10().fract() - 0.301).abs() < 0.01 { 2.5 } else { 2.0 };
        }
        let (el, t) = (m as f32 * k, loin(m));
        let ex = x + l - el - 10.0 * s;
        wd.ui.rond(ex - 4.0 * s, y + ht - 24.0 * s, el + 8.0 * s, 18.0 * s, 4.0 * s, voile(NUIT, 0.7));
        wd.ui.text(ex, y + ht - 21.0 * s, s, &t, TEXTE);
        wd.ui.rond(ex, y + ht - 10.0 * s, el, 1.5 * s, 0.75 * s, TEXTE);
    }
    if let Some(q) = poser {
        g.poser_repere(Some(q));
        let mut c = g.carto.borrow_mut();
        let n = c.reperes.len();
        if let Some(p) = c.plan.as_mut() {
            p.nomme = n.checked_sub(1);
            p.defile = f32::MAX;
        }
    }
    let mut ouvrir_globe = false;
    for (i, nom, by) in boutons {
        if crate::accueil::icone(wd, bx, by, c20, i, nom) {
            match i {
                Icone::Globe => ouvrir_globe = true,
                _ => {
                    if let Some(p) = g.carto.get_mut().plan.as_mut() {
                        p.centre = (ici[0], ici[2]);
                    }
                }
            }
        }
    }

    // Les reperes de cette Terre-ci.
    crate::accueil::fond_de_barre(wd, barre, w, h);
    let (rx, rl) = (barre + 12.0 * s, BARRE * s - 24.0 * s);
    wd.ui.title(rx, 13.0 * s, 1.4 * s, "Repères", TEXTE);
    if wd.fort(rx, h - 34.0 * s, rl, 22.0 * s, 1.0, "Ajouter ici") {
        g.poser_repere(None);
        let mut c = g.carto.borrow_mut();
        let n = c.reperes.len();
        if let Some(p) = c.plan.as_mut() {
            p.nomme = n.checked_sub(1);
            p.defile = f32::MAX;
        }
    }
    let mort = g.mort_a_montrer(&g.carto.borrow());
    let mut c = g.carto.borrow_mut();
    let Some(mut p) = c.plan.take() else { return };
    let (haut, bas) = (36.0 * s, h - 42.0 * s);
    let rang = 26.0 * s;
    let liste: Vec<usize> = (0..c.reperes.len()).filter(|k| c.reperes[*k].dim == dim).collect();
    let total = (liste.len() + mort.is_some() as usize) as f32 * rang;
    if wd.mouse.0 > barre && inp.scroll != 0.0 {
        p.defile -= inp.scroll * rang;
    }
    p.defile = p.defile.clamp(0.0, (total - (bas - haut)).max(0.0));
    if total == 0.0 {
        for (k, t) in crate::chatbox::wrap(&crate::langue::tr("Un clic droit sur la carte pose un repère."), s, rl).iter().enumerate() {
            wd.ui.text(rx, haut + 4.0 * s + k as f32 * 11.0 * s, s, t.trim_start(), DOUX);
        }
    }
    let mark = wd.ui.v.len();
    let dans = wd.mouse.1 >= haut && wd.mouse.1 < bas;
    let clic = std::mem::replace(&mut wd.click, false);
    wd.click = clic && dans;
    let mut ry = haut - p.defile;
    let distance = |q: [i32; 3]| ((q[0] as f64 - ici[0]).powi(2) + (q[2] as f64 - ici[2]).powi(2)).sqrt();
    let (mut change, mut retire) = (false, None);
    if let Some(m) = mort {
        let sur = dans && wd.over(rx, ry, rl, rang - 2.0 * s);
        wd.ui.rond(rx, ry, rl, rang - 2.0 * s, 5.0 * s, voile(if sur { SURVOL } else { PANNEAU }, 0.9));
        wd.ui.icone(rx + 6.0 * s, ry + 7.0 * s, 10.0 * s, Icone::Croix, TEXTE);
        wd.ui.gras(rx + 21.0 * s, ry + 3.0 * s, s, "Dernière mort", TEXTE);
        wd.ui.text(rx + 21.0 * s, ry + 13.0 * s, 0.85 * s, &loin(distance([m[0], m[1], m[2]])), DOUX);
        let ix = rx + rl - 17.0 * s;
        if dans && wd.over(ix, ry, 17.0 * s, rang) && wd.click {
            c.mort_vue = Some(m);
            change = true;
        } else if sur && wd.click {
            p.centre = (m[0] as f64, m[2] as f64);
        }
        wd.ui.icone(ix, ry + 7.0 * s, 10.0 * s, Icone::Corbeille, DOUX);
        ry += rang;
    }
    for k in liste {
        let nomme = p.nomme == Some(k);
        if nomme {
            let mut nom = std::mem::take(&mut c.reperes[k].nom);
            type_into(&mut nom, inp, 32, |c| !c.is_control());
            crate::osk::want(&nom);
            c.reperes[k].nom = nom;
            if inp.pressed.contains(&KeyCode::Enter) || inp.pressed.contains(&KeyCode::NumpadEnter) || (clic && !wd.over(rx, ry, rl, rang)) {
                p.nomme = None;
                change = true;
            }
        }
        let r = c.reperes[k].clone();
        let sur = dans && wd.over(rx, ry, rl, rang - 2.0 * s);
        wd.ui.rond(rx, ry, rl, rang - 2.0 * s, 5.0 * s, voile(if sur || nomme { SURVOL } else { PANNEAU }, 0.9));
        // Sa couleur : un clic prend la suivante.
        let pastille = dans && wd.over(rx, ry, 19.0 * s, rang);
        wd.ui.rond(rx + 6.0 * s, ry + 7.0 * s, 10.0 * s, 10.0 * s, 5.0 * s, voile(couleur(r.couleur), if r.montre { 1.0 } else { 0.35 }));
        let large = rl - 21.0 * s - if sur { 48.0 * s } else { 6.0 * s };
        let texte = if nomme && clin { format!("{}|", r.nom) } else { r.nom.clone() };
        wd.ui.gras(rx + 21.0 * s, ry + 3.0 * s, s, &coupe(&texte, large, s), if r.montre { TEXTE } else { PALE });
        wd.ui.text(rx + 21.0 * s, ry + 13.0 * s, 0.85 * s, &loin(distance(r.pos)), DOUX);
        let mut fait = false;
        if sur {
            for (j, i) in [Icone::Crayon, Icone::Oeil, Icone::Corbeille].into_iter().enumerate() {
                let ix = rx + rl - (3 - j) as f32 * 16.0 * s;
                let la = wd.over(ix, ry, 16.0 * s, rang);
                wd.ui.icone(ix + 3.0 * s, ry + 7.0 * s, 10.0 * s, i, if la { TEXTE } else { DOUX });
                if la && wd.click {
                    fait = true;
                    change = true;
                    match j {
                        0 => p.nomme = Some(k),
                        1 => c.reperes[k].montre = !r.montre,
                        _ => retire = Some(k),
                    }
                }
            }
        }
        if pastille && wd.click {
            c.reperes[k].couleur = (r.couleur + 1) % COULEURS.len() as u8;
            change = true;
        } else if sur && wd.click && !fait && !nomme {
            p.centre = (r.pos[0] as f64, r.pos[2] as f64);
        }
        ry += rang;
    }
    wd.ui.rogner(mark, [barre, haut, w - barre, bas - haut]);
    wd.click = clic;
    if let Some(k) = retire {
        c.reperes.remove(k);
        p.nomme = None;
    }
    if change {
        c.garder_reperes();
    }
    c.plan = Some(p);
    drop(c);
    if ouvrir_globe {
        g.carto.get_mut().plan = None;
        let (la, lo) = shared::planete::globe::latlon_de(ici[0], ici[2]);
        sh.carte = Some(crate::carte::Carte::globe([la, lo]));
        sh.screen = Screen::Carte;
    }
}

impl Carto {
    /// L'ecran de la carte attend du texte : les lettres vont au nom du repere.
    pub fn ecrit(&self) -> bool {
        self.plan.as_ref().is_some_and(|p| p.nomme.is_some())
    }
    /// Quitte la saisie d'un nom ; faux s'il n'y en avait pas.
    pub fn lacher(&mut self) -> bool {
        let fini = self.plan.as_mut().and_then(|p| p.nomme.take()).is_some();
        if fini {
            self.garder_reperes();
        }
        fini
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn les_reperes_se_relisent() {
        let r = Repere { pos: [-12, 64, 5_123_456], dim: terre::GLOBE, couleur: 3, montre: false, nom: "Chez moi, au bord du lac".into() };
        assert_eq!(Repere::lire(&r.ligne()), Some(r));
        assert_eq!(Repere::lire("1 2 3"), None);
    }

    /// Ce que l'on a vu se retrouve sur le disque, et l'apercu aussi.
    #[test]
    fn une_region_se_garde() {
        let d = PathBuf::from("../target/essai-cartes");
        let _ = std::fs::remove_dir_all(&d);
        let mut c = Carto::default();
        (c.ou, c.dossier, c.pret) = (Some(("essai".into(), 0)), d.clone(), true);
        assert!(c.region((CIEL, -1, 2), true));
        let px: [u16; 256] = std::array::from_fn(|i| 1 + i as u16 * 7);
        c.poser(CIEL, -1, 64, &px);
        assert!(c.regions[&(CIEL, -1, 2)].sale);
        drop(c);
        let mut c = Carto::default();
        (c.ou, c.dossier) = (Some(("essai".into(), 0)), d.clone());
        c.dire(Ordre::Ouvrir(d.clone()));
        c.dire(Ordre::Lire(d.clone(), -1, 2));
        let f = c.fil.as_ref().unwrap();
        let (a, b) = (f.1.recv().unwrap(), f.1.recv().unwrap());
        let Fait::Ouvert(_, l) = a else { panic!("les apercus d'abord") };
        assert_eq!((l.len(), l[0].0, l[0].1), (1, -1, 2));
        assert!(l[0].2.iter().any(|v| *v != 0));
        let Fait::Lu(_, _, _, Some(v)) = b else { panic!("la region") };
        assert_eq!(v[REG - 16..REG], px[..16]);
        assert_eq!(v[0], 0);
        drop(c);
        let _ = std::fs::remove_dir_all(&d);
    }

    /// Une tuile lointaine montre la moyenne de ce qu'elle couvre, une tuile proche les vrais points.
    #[test]
    fn les_tuiles_montrent_ce_qui_est_vu() {
        let mut c = Carto::default();
        c.pret = true;
        assert!(c.region((GROTTE, 0, 0), true));
        c.poser(GROTTE, 3, 5, &[c565([200, 100, 40]); 256]);
        let pres = c.peinte((GROTTE, 0, 0, 0)).unwrap();
        assert_eq!(pres[5 * 16 * TUILE + 3 * 16], c565([200, 100, 40]));
        assert_eq!(pres[0], 0);
        for n in 1..=LOIN {
            let t = c.peinte((GROTTE, n, 0, 0)).unwrap();
            let (x, z) = ((3 * 16 + 8) >> n, (5 * 16 + 8) >> n);
            let v = rvb(t[z * TUILE + x]);
            assert!(v[0].abs_diff(200) < 12 && v[1].abs_diff(100) < 12, "grossissement {n} : {v:?}");
        }
        assert!(c.peinte((GROTTE, 1, 9, 9)).is_none());
        // Les places de la page se reprennent aux plus vieilles tuiles.
        for k in 0..100 {
            c.image += 1;
            c.region((GROTTE, k, 0), true);
            assert!(c.tuile((GROTTE, 0, 2 * k, 0), &mut 1).is_some());
        }
        assert_eq!(c.tuiles.len(), RANG * RANG);
        assert_eq!(c.tuiles.values().map(|t| t.place).collect::<HashSet<_>>().len(), RANG * RANG);
    }

    #[test]
    fn les_coins_sont_ronds() {
        let b = bandes([10.0, 20.0, 100.0, 60.0], 8.0);
        assert_eq!(b.len(), 17);
        let aire: f32 = b.iter().map(|r| r[2] * r[3]).sum();
        let vraie = 100.0 * 60.0 - (4.0 - std::f32::consts::PI) * 64.0;
        assert!((aire - vraie).abs() < 8.0, "{aire} contre {vraie}");
    }
}
