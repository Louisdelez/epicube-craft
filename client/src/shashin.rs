//! Vague 6 des extensions (C18, `docs/plan-extensions.md`) : les captures, dans le jeu lui-meme.
//! - La taille des captures (Fabrishot) : F2 dessine l'image hors ecran a deux ou quatre fois la taille de la
//!   fenetre, ou en 8K, en 16K (selon ce que permet la carte), avec ou sans l'interface (voir `Gfx::begin_shot`).
//! - La galerie (Screenshot Viewer) : le dossier des captures, de la plus recente a la plus ancienne, en vignettes
//!   par pages, et une image en grand avec son nom, sa date et son poids. Les images sont lues et reduites hors du
//!   fil principal ; seules les vignettes de la page et une image en grand tiennent en memoire, dans une page a part
//!   (`Gfx::write_photo`), rendue a la fermeture de la galerie.
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{mpsc, Arc};

/// Le dossier des captures (F2), relatif au dossier du jeu.
pub const DIR: &str = "captures";

/// Les tailles proposees (reglage « Taille des captures ») : l'ecran, deux et quatre fois l'ecran, 8K et 16K sur
/// le plus grand cote.
pub const SIZES: [&str; 5] = ["Écran", "2×", "4×", "8K", "16K"];

/// Au-dela, la capture rapetisse : 16K en 16/9. Le temps d'une image, la carte garde pour chaque pixel la scene,
/// sa profondeur (et sa copie), l'image finale et sa lecture, soit une vingtaine d'octets (environ 3 Go en 16K).
pub const MAX_PIXELS: u64 = 15360 * 8640;

/// Au-dela de ce nombre de pixels, l'anticrenelage MSAA (quatre echantillons par pixel) saute pour la capture :
/// l'image est deja plusieurs fois plus fine que l'ecran.
pub const MSAA_PIXELS: u64 = 3840 * 2160;

/// La taille, en pixels, d'une capture au choix `choice` (`SIZES`) pour une fenetre de `win` pixels : le rapport de
/// la fenetre est garde ; elle tient dans la plus grande texture de la carte (`max_side`), dans le plus grand tampon
/// (`max_bytes`, la lecture de l'image : 4 octets par pixel, lignes alignees sur 256) et dans `MAX_PIXELS`.
pub fn shot_size(win: (u32, u32), choice: u8, max_side: u32, max_bytes: u64) -> (u32, u32) {
    let (w, h) = (win.0.max(1) as f64, win.1.max(1) as f64);
    let long = w.max(h);
    let k = match choice {
        0 => 1.0,
        1 => 2.0,
        2 => 4.0,
        3 => 7680.0 / long,
        _ => 15360.0 / long,
    };
    let (tw, th) = (w * k, h * k);
    // Ce que la carte et la memoire permettent : on reduit d'un seul facteur, sans deformer.
    let mut fit = 1.0f64.min(max_side.max(1) as f64 / tw).min(max_side.max(1) as f64 / th);
    fit = fit.min((MAX_PIXELS as f64 / (tw * th)).sqrt());
    fit = fit.min((max_bytes as f64 / ((tw * 4.0 + 256.0) * th)).sqrt());
    let (mut ow, mut oh) = (((tw * fit).floor() as u32).max(1), ((th * fit).floor() as u32).max(1));
    // Les arrondis ne doivent rien faire deborder.
    while ow > 1 && oh > 1 && (ow > max_side || oh > max_side || readback_bytes(ow, oh) > max_bytes) {
        (ow, oh) = (ow - 1, ((ow - 1) as f64 * th / tw).floor().max(1.0) as u32);
    }
    (ow, oh)
}

/// La place du tampon de lecture d'une image : 4 octets par pixel, chaque ligne alignee sur 256 octets (wgpu).
pub fn readback_bytes(w: u32, h: u32) -> u64 {
    (w as u64 * 4).div_ceil(256) * 256 * h as u64
}

/// Une image de `img` pixels reduite pour tenir dans `room`, sans deformer ni agrandir (au moins un pixel).
pub fn fit(img: (u32, u32), room: (u32, u32)) -> (u32, u32) {
    let (w, h) = (img.0.max(1) as f64, img.1.max(1) as f64);
    let k = 1.0f64.min(room.0 as f64 / w).min(room.1 as f64 / h);
    (((w * k).round() as u32).clamp(1, img.0.max(1)), ((h * k).round() as u32).clamp(1, img.1.max(1)))
}

/// Une capture du dossier : son chemin, son nom, sa date (secondes depuis 1970) et son poids (octets).
#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub path: PathBuf,
    pub name: String,
    pub secs: u64,
    pub bytes: u64,
}

/// Les captures (PNG) du dossier `dir`, de la plus recente a la plus ancienne. Les dossiers des panoramas
/// (F3 + F2) n'y sont pas : leurs six vues ne sont pas des captures a regarder une a une.
pub fn list(dir: &Path) -> Vec<Entry> {
    let mut out: Vec<Entry> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let path = e.path();
            let png = path.extension().is_some_and(|x| x.eq_ignore_ascii_case("png"));
            let meta = e.metadata().ok().filter(|m| m.is_file() && png)?;
            let secs = meta.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs());
            Some(Entry { name: e.file_name().to_string_lossy().into_owned(), path, secs, bytes: meta.len() })
        })
        .collect();
    sort_newest(&mut out);
    out
}

/// La plus recente d'abord ; a la meme seconde, le nom le plus grand (« ..._1.png » apres « ....png »).
pub fn sort_newest(v: &mut [Entry]) {
    v.sort_by(|a, b| b.secs.cmp(&a.secs).then_with(|| b.name.cmp(&a.name)));
}

/// Les vignettes d'une page : quatre colonnes, trois rangees.
pub const COLS: usize = 4;
pub const ROWS: usize = 3;
pub const PER_PAGE: usize = COLS * ROWS;

/// Le nombre de pages pour `n` captures (une page vide s'il n'y en a pas).
pub fn pages(n: usize) -> usize {
    n.div_ceil(PER_PAGE).max(1)
}

/// Les captures de la page `page`.
pub fn page_range(page: usize, n: usize) -> std::ops::Range<usize> {
    let a = (page * PER_PAGE).min(n);
    a..(a + PER_PAGE).min(n)
}

/// La page ou se trouve la capture `index`.
pub fn page_of(index: usize) -> usize {
    index / PER_PAGE
}

/// La page des images (`Gfx::write_photo`) : un carre de `SIDE` pixels. En haut, l'image en grand (`VIEW`) ;
/// dessous, les vignettes de la page, dans des cases de `CELL`, six par rangee.
pub const SIDE: u32 = 2048;
pub const VIEW: (u32, u32) = (2048, 1152);
pub const CELL: (u32, u32) = (320, 180);
const CELLS_PER_ROW: u32 = SIDE / CELL.0;

/// Le coin, en pixels de la page des images, de la case de la vignette `slot`.
pub fn cell_origin(slot: usize) -> (u32, u32) {
    ((slot as u32 % CELLS_PER_ROW) * CELL.0, VIEW.1 + (slot as u32 / CELLS_PER_ROW) * CELL.1)
}

/// Les coordonnees de texture (u0, v0, u1, v1) d'un rectangle de la page des images.
pub fn uv(x: u32, y: u32, w: u32, h: u32) -> [f32; 4] {
    let s = SIDE as f32;
    [x as f32 / s, y as f32 / s, (x + w) as f32 / s, (y + h) as f32 / s]
}

/// Une image lue et reduite : ses pixels RVBA, sa taille, et la taille du fichier d'origine.
pub struct Img {
    pub rgba: Vec<u8>,
    pub w: u32,
    pub h: u32,
    pub full: (u32, u32),
}

/// Lit une image PNG et la reduit pour tenir dans `room` (moyenne des pixels qui tombent dans chaque pixel reduit).
/// Les lignes sont lues une a une : une capture en 16K ne tient jamais en entier en memoire.
pub fn load_fit(path: &Path, room: (u32, u32)) -> Option<Img> {
    let file = std::fs::File::open(path).ok()?;
    let mut dec = png::Decoder::new_with_limits(std::io::BufReader::new(file), png::Limits { bytes: usize::MAX });
    dec.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = dec.read_info().ok()?;
    let (w, h) = (reader.info().width, reader.info().height);
    if w == 0 || h == 0 {
        return None;
    }
    let (ow, oh) = fit((w, h), room);
    let chans = match reader.output_color_type().0 {
        png::ColorType::Grayscale => 1,
        png::ColorType::GrayscaleAlpha => 2,
        png::ColorType::Rgb | png::ColorType::Indexed => 3,
        png::ColorType::Rgba => 4,
    };
    let mut down = Down::new(w, h, ow, oh);
    if reader.info().interlaced {
        // Rare (le jeu n'en ecrit pas) : l'image entiere, puis la reduction.
        let mut buf = vec![0; reader.output_buffer_size()];
        let frame = reader.next_frame(&mut buf).ok()?;
        for (y, row) in buf.chunks(frame.line_size).take(h as usize).enumerate() {
            down.row(y as u32, row, chans);
        }
    } else {
        let mut y = 0;
        while let Some(row) = reader.next_row().ok()? {
            down.row(y, row.data(), chans);
            y += 1;
        }
    }
    Some(Img { rgba: down.finish(), w: ow, h: oh, full: (w, h) })
}

/// La reduction d'une image ligne par ligne : chaque pixel reduit est la moyenne des pixels qui y tombent.
struct Down {
    h: u32,
    ow: u32,
    oh: u32,
    /// La colonne reduite de chaque colonne de l'image.
    col: Vec<u32>,
    sum: Vec<u32>,
    count: Vec<u32>,
    cur: u32,
    out: Vec<u8>,
}

impl Down {
    fn new(w: u32, h: u32, ow: u32, oh: u32) -> Down {
        let col = (0..w).map(|x| (x as u64 * ow as u64 / w as u64) as u32).collect();
        Down { h, ow, oh, col, sum: vec![0; ow as usize * 4], count: vec![0; ow as usize], cur: 0, out: vec![0; (ow * oh * 4) as usize] }
    }

    fn row(&mut self, y: u32, data: &[u8], chans: usize) {
        let oy = (y as u64 * self.oh as u64 / self.h as u64) as u32;
        if oy != self.cur {
            self.flush();
            self.cur = oy;
        }
        for (x, px) in data.chunks_exact(chans).enumerate().take(self.col.len()) {
            let rgba = match chans {
                1 => [px[0], px[0], px[0], 255],
                2 => [px[0], px[0], px[0], px[1]],
                3 => [px[0], px[1], px[2], 255],
                _ => [px[0], px[1], px[2], px[3]],
            };
            let o = self.col[x] as usize;
            for c in 0..4 {
                self.sum[o * 4 + c] += rgba[c] as u32;
            }
            self.count[o] += 1;
        }
    }

    fn flush(&mut self) {
        if self.cur >= self.oh {
            return;
        }
        let base = (self.cur * self.ow * 4) as usize;
        for o in 0..self.ow as usize {
            let n = self.count[o].max(1);
            for c in 0..4 {
                self.out[base + o * 4 + c] = (self.sum[o * 4 + c] / n) as u8;
            }
        }
        self.sum.iter_mut().for_each(|v| *v = 0);
        self.count.iter_mut().for_each(|v| *v = 0);
    }

    fn finish(mut self) -> Vec<u8> {
        self.flush();
        self.out
    }
}

/// Une demande au fil de lecture : son numero, la case visee, le fichier, la place.
struct Job {
    ticket: u64,
    slot: usize,
    path: PathBuf,
    room: (u32, u32),
}

/// Une image lue (ou None si elle n'a pas pu l'etre).
struct Done {
    ticket: u64,
    slot: usize,
    img: Option<Img>,
}

/// Un fil qui lit et reduit les images, une a une, dans l'ordre des demandes. Les demandes plus anciennes que
/// `floor` (une autre page, une autre image) sont sautees. Le fil s'arrete avec son `Loader`.
struct Loader {
    tx: mpsc::Sender<Job>,
    rx: mpsc::Receiver<Done>,
    floor: Arc<AtomicU64>,
}

impl Loader {
    fn new(name: &str) -> Loader {
        let (tx, jobs) = mpsc::channel::<Job>();
        let (done, rx) = mpsc::channel();
        let floor = Arc::new(AtomicU64::new(0));
        let seen = floor.clone();
        let _ = std::thread::Builder::new().name(name.to_string()).spawn(move || {
            for job in jobs {
                if job.ticket < seen.load(Ordering::Relaxed) {
                    continue;
                }
                let img = load_fit(&job.path, job.room);
                if done.send(Done { ticket: job.ticket, slot: job.slot, img }).is_err() {
                    break;
                }
            }
        });
        Loader { tx, rx, floor }
    }
}

/// Ce que tient une case de la page des images : quelle capture, a quelle taille demandee, sous quel numero, et
/// l'image une fois arrivee (sa taille reduite et celle d'origine ; None : illisible).
#[derive(Clone, Default)]
struct Slot {
    path: PathBuf,
    room: (u32, u32),
    ticket: u64,
    got: Option<Option<((u32, u32), (u32, u32))>>,
}

/// Une image a ecrire dans la page des images : son coin, sa taille et ses pixels.
pub struct Upload {
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
    pub rgba: Vec<u8>,
}

/// L'image d'une case, prete a dessiner : ses coordonnees dans la page des images, sa taille reduite et sa taille
/// d'origine.
pub struct Shown {
    pub uv: [f32; 4],
    pub size: (u32, u32),
    pub full: (u32, u32),
}

/// L'etat d'une case : rien de demande, en lecture, illisible, ou prete.
pub enum State {
    Loading,
    Broken,
    Ready(Shown),
}

/// La galerie des captures, ouverte depuis l'ecran titre ou la pause.
pub struct Galerie {
    /// L'ecran ou revenir.
    pub back: crate::Screen,
    pub items: Vec<Entry>,
    pub page: usize,
    /// La capture regardee en grand (son rang dans `items`).
    pub open: Option<usize>,
    /// La suppression de la capture regardee attend sa confirmation.
    pub confirm: bool,
    /// Un mot sous les boutons (« Capture supprimée. »...).
    pub note: Option<String>,
    dir: PathBuf,
    thumbs: Vec<Slot>,
    view: Slot,
    ticket: u64,
    thumb_loader: Loader,
    view_loader: Loader,
    uploads: Vec<Upload>,
    listed: std::time::Instant,
}

impl Galerie {
    pub fn open(back: crate::Screen) -> Galerie {
        Galerie::at(Path::new(DIR), back)
    }

    pub fn at(dir: &Path, back: crate::Screen) -> Galerie {
        Galerie {
            back,
            items: list(dir),
            page: 0,
            open: None,
            confirm: false,
            note: None,
            dir: dir.to_path_buf(),
            thumbs: vec![Slot::default(); PER_PAGE],
            view: Slot::default(),
            ticket: 0,
            thumb_loader: Loader::new("galerie-vignettes"),
            view_loader: Loader::new("galerie-image"),
            uploads: Vec::new(),
            listed: std::time::Instant::now(),
        }
    }

    /// Relit le dossier (toutes les deux secondes, et apres une suppression) : une capture prise entre-temps (F2
    /// marche aussi dans les menus) apparait en tete. L'image regardee reste la meme si elle existe encore.
    pub fn refresh(&mut self, force: bool) {
        if !force && self.listed.elapsed().as_secs_f32() < 2.0 {
            return;
        }
        self.listed = std::time::Instant::now();
        let items = list(&self.dir);
        if items == self.items {
            return;
        }
        let old = self.open;
        let seen = old.and_then(|i| self.items.get(i)).map(|e| e.path.clone());
        self.items = items;
        // Disparue (supprimee), elle laisse sa place a la suivante, plus ancienne.
        self.open = match (old, seen) {
            (Some(i), Some(p)) if !self.items.is_empty() => Some(self.items.iter().position(|e| e.path == p).unwrap_or(i.min(self.items.len() - 1))),
            _ => None,
        };
        self.page = match self.open {
            Some(i) => page_of(i),
            None => self.page.min(pages(self.items.len()) - 1),
        };
    }

    pub fn pages(&self) -> usize {
        pages(self.items.len())
    }

    /// Change de page : les vignettes de l'ancienne ne sont plus attendues.
    pub fn set_page(&mut self, page: usize) {
        let page = page.min(self.pages() - 1);
        if page != self.page {
            self.page = page;
            self.thumb_loader.floor.store(self.ticket + 1, Ordering::Relaxed);
        }
    }

    /// Ouvre une capture en grand (et sa page derriere elle).
    pub fn show(&mut self, index: usize) {
        if index < self.items.len() {
            self.open = Some(index);
            self.confirm = false;
            self.set_page(page_of(index));
        }
    }

    /// La capture precedente ou suivante (`step` -1 ou 1), en boucle.
    pub fn step(&mut self, step: i32) {
        if let Some(i) = self.open {
            let n = self.items.len() as i32;
            if n > 0 {
                self.show((i as i32 + step).rem_euclid(n) as usize);
            }
        }
    }

    pub fn current(&self) -> Option<&Entry> {
        self.open.and_then(|i| self.items.get(i))
    }

    /// Supprime pour de bon la capture regardee (apres confirmation), puis montre la suivante.
    pub fn delete_current(&mut self) {
        self.confirm = false;
        let Some(e) = self.current().cloned() else { return };
        match std::fs::remove_file(&e.path) {
            Ok(()) => self.note = Some(format!("{} supprimée.", e.name)),
            Err(err) => self.note = Some(format!("Suppression impossible : {err}")),
        }
        self.refresh(true);
        if self.items.is_empty() {
            self.open = None;
        }
    }

    fn next_ticket(&mut self) -> u64 {
        self.ticket += 1;
        self.ticket
    }

    /// L'etat de la vignette `slot` de la page, demandee a la taille `room` (en pixels de l'ecran) : la demande part
    /// si la case tient une autre capture ou une autre taille.
    pub fn thumb(&mut self, slot: usize, room: (u32, u32)) -> State {
        let room = (room.0.clamp(1, CELL.0), room.1.clamp(1, CELL.1));
        let Some(path) = self.items.get(self.page * PER_PAGE + slot).map(|e| e.path.clone()) else { return State::Broken };
        let s = &self.thumbs[slot];
        if s.path != path || s.room != room || s.ticket == 0 {
            let ticket = self.next_ticket();
            let _ = self.thumb_loader.tx.send(Job { ticket, slot, path: path.clone(), room });
            self.thumbs[slot] = Slot { path, room, ticket, got: None };
        }
        let (x, y) = cell_origin(slot);
        state(&self.thumbs[slot], x, y)
    }

    /// L'etat de l'image en grand, demandee a la taille `room`.
    pub fn view(&mut self, room: (u32, u32)) -> State {
        let room = (room.0.clamp(1, VIEW.0), room.1.clamp(1, VIEW.1));
        let Some(path) = self.current().map(|e| e.path.clone()) else { return State::Broken };
        if self.view.path != path || self.view.room != room || self.view.ticket == 0 {
            let ticket = self.next_ticket();
            // L'image d'avant n'est plus attendue.
            self.view_loader.floor.store(ticket, Ordering::Relaxed);
            let _ = self.view_loader.tx.send(Job { ticket, slot: usize::MAX, path: path.clone(), room });
            self.view = Slot { path, room, ticket, got: None };
        }
        state(&self.view, 0, 0)
    }

    /// Les images arrivees : elles prennent leur case et partent vers la page des images (`take_uploads`).
    pub fn poll(&mut self) {
        while let Ok(d) = self.thumb_loader.rx.try_recv() {
            let Some(slot) = self.thumbs.get_mut(d.slot).filter(|s| s.ticket == d.ticket) else { continue };
            let (x, y) = cell_origin(d.slot);
            slot.got = Some(accept(d.img, x, y, &mut self.uploads));
        }
        while let Ok(d) = self.view_loader.rx.try_recv() {
            if self.view.ticket == d.ticket {
                self.view.got = Some(accept(d.img, 0, 0, &mut self.uploads));
            }
        }
    }

    pub fn take_uploads(&mut self) -> Vec<Upload> {
        std::mem::take(&mut self.uploads)
    }
}

fn accept(img: Option<Img>, x: u32, y: u32, uploads: &mut Vec<Upload>) -> Option<((u32, u32), (u32, u32))> {
    let img = img?;
    let got = ((img.w, img.h), img.full);
    uploads.push(Upload { x, y, w: img.w, h: img.h, rgba: img.rgba });
    Some(got)
}

fn state(s: &Slot, x: u32, y: u32) -> State {
    match s.got {
        None => State::Loading,
        Some(None) => State::Broken,
        Some(Some((size, full))) => State::Ready(Shown { uv: uv(x, y, size.0, size.1), size, full }),
    }
}

/// Le poids d'un fichier, en francais : « 812 Ko », « 3,4 Mo ».
pub fn weight(bytes: u64) -> String {
    if bytes < 1024 * 1024 {
        format!("{} Ko", bytes.div_ceil(1024))
    } else {
        format!("{:.1} Mo", bytes as f64 / (1024.0 * 1024.0)).replace('.', ",")
    }
}

/// La date d'une capture, en temps universel comme son nom : « 05/12/2026 à 14:03 ».
pub fn date(secs: u64) -> String {
    // `stamp` : « 2026-12-05_14.03.22 ».
    let s = crate::stamp(secs as i64);
    let (day, time) = s.split_once('_').unwrap_or((&s, ""));
    let d: Vec<&str> = day.split('-').collect();
    let t: Vec<&str> = time.split('.').collect();
    match (&d[..], &t[..]) {
        ([y, m, dd], [hh, mm, _]) => format!("{dd}/{m}/{y} à {hh}:{mm}"),
        _ => s.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shot_sizes_follow_the_window_and_the_card() {
        let big = u64::MAX;
        assert_eq!(shot_size((1280, 720), 0, 8192, big), (1280, 720));
        assert_eq!(shot_size((1280, 720), 1, 8192, big), (2560, 1440));
        assert_eq!(shot_size((1280, 720), 2, 8192, big), (5120, 2880));
        assert_eq!(shot_size((1280, 720), 3, 8192, big), (7680, 4320));
        // 16K demande une carte qui va jusqu'a 16384 ; sinon, le plus grand qui tient.
        assert_eq!(shot_size((1280, 720), 4, 16384, big), (15360, 8640));
        assert_eq!(shot_size((1280, 720), 4, 8192, big), (8192, 4608));
        // Une fenetre en hauteur : le grand cote est la hauteur.
        assert_eq!(shot_size((720, 1280), 3, 8192, big), (4320, 7680));
        // Quatre fois un ecran 2880 x 1800 depasse 16384 de large.
        let (w, h) = shot_size((2880, 1800), 2, 16384, big);
        assert!(w <= 16384 && h <= 16384 && (w as u64 * h as u64) <= MAX_PIXELS);
        assert!((w as f64 / h as f64 - 1.6).abs() < 0.01);
        // Le tampon de lecture le plus grand de la carte borne aussi la capture.
        let (w, h) = shot_size((1920, 1080), 2, 16384, 256 << 20);
        assert!(readback_bytes(w, h) <= 256 << 20, "{w} x {h}");
        assert!(w > 7000 && (w as f64 / h as f64 - 16.0 / 9.0).abs() < 0.01);
    }

    #[test]
    fn fit_keeps_the_shape_and_never_grows() {
        assert_eq!(fit((1920, 1080), (320, 180)), (320, 180));
        assert_eq!(fit((1080, 1920), (320, 180)), (101, 180));
        assert_eq!(fit((100, 50), (320, 180)), (100, 50));
        assert_eq!(fit((15360, 8640), (2048, 1152)), (2048, 1152));
        assert_eq!(fit((4000, 1), (320, 180)), (320, 1));
    }

    fn entry(name: &str, secs: u64) -> Entry {
        Entry { path: PathBuf::from(name), name: name.into(), secs, bytes: 0 }
    }

    #[test]
    fn newest_first() {
        let mut v = vec![entry("a.png", 10), entry("c.png", 30), entry("b.png", 20), entry("c_1.png", 30)];
        sort_newest(&mut v);
        let names: Vec<&str> = v.iter().map(|e| e.name.as_str()).collect();
        assert_eq!(names, ["c_1.png", "c.png", "b.png", "a.png"]);
    }

    #[test]
    fn paging() {
        assert_eq!(pages(0), 1);
        assert_eq!(pages(12), 1);
        assert_eq!(pages(13), 2);
        assert_eq!(page_range(0, 5), 0..5);
        assert_eq!(page_range(1, 30), 12..24);
        assert_eq!(page_range(2, 30), 24..30);
        assert_eq!(page_range(9, 30), 30..30);
        assert_eq!(page_of(11), 0);
        assert_eq!(page_of(12), 1);
    }

    #[test]
    fn the_cells_fit_in_the_photo_page() {
        for slot in 0..PER_PAGE {
            let (x, y) = cell_origin(slot);
            assert!(x + CELL.0 <= SIDE && y + CELL.1 < SIDE, "case {slot}");
            assert!(y >= VIEW.1);
        }
        // Les coordonnees restent sous 1 : la page des images n'a qu'une couche (le shader lit la couche dans v).
        assert!(uv(0, 0, VIEW.0, VIEW.1)[3] < 1.0);
    }

    #[test]
    fn words() {
        assert_eq!(weight(1000), "1 Ko");
        assert_eq!(weight(3_565_158), "3,4 Mo");
        assert_eq!(date(1_796_479_402), "05/12/2026 à 14:03");
    }

    /// La galerie lit le dossier, de la plus recente a la plus ancienne, et en fait des vignettes reduites.
    #[test]
    fn gallery_lists_and_shrinks() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../target/essai-galerie-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("panorama-1")).unwrap();
        // Une image de 64 x 36 : moitie gauche rouge, moitie droite bleue.
        let px: Vec<u8> = (0..64 * 36).flat_map(|i| if i % 64 < 32 { [255, 0, 0, 255] } else { [0, 0, 255, 255] }).collect();
        assert!(crate::gfx::save_png(&dir.join("vieille.png"), &px, 64, 36));
        std::fs::write(dir.join("notes.txt"), "pas une image").unwrap();
        let old = std::time::SystemTime::now() - std::time::Duration::from_secs(3600);
        std::fs::File::options().write(true).open(dir.join("vieille.png")).unwrap().set_modified(old).unwrap();
        assert!(crate::gfx::save_png(&dir.join("neuve.png"), &px, 64, 36));
        let items = list(&dir);
        let names: Vec<&str> = items.iter().map(|e| e.name.as_str()).collect();
        assert_eq!(names, ["neuve.png", "vieille.png"]);
        let img = load_fit(&items[0].path, (16, 16)).unwrap();
        assert_eq!((img.w, img.h, img.full), (16, 9, (64, 36)));
        assert_eq!(&img.rgba[..4], &[255, 0, 0, 255]);
        assert_eq!(&img.rgba[(15 * 4)..(16 * 4)], &[0, 0, 255, 255]);
        // Par le fil de lecture : la vignette arrive, et part vers la page des images.
        let mut g = Galerie::at(&dir, crate::Screen::Title);
        assert!(matches!(g.thumb(0, (32, 18)), State::Loading));
        let t = std::time::Instant::now();
        while g.uploads.is_empty() && t.elapsed().as_secs() < 10 {
            std::thread::sleep(std::time::Duration::from_millis(5));
            g.poll();
        }
        match g.thumb(0, (32, 18)) {
            State::Ready(s) => assert_eq!((s.size, s.full), ((32, 18), (64, 36))),
            _ => panic!("vignette absente"),
        }
        let up = g.take_uploads();
        assert_eq!((up[0].x, up[0].y, up[0].w, up[0].h, up[0].rgba.len()), (0, VIEW.1, 32, 18, 32 * 18 * 4));
        // La suppression : la suivante prend sa place.
        g.show(0);
        g.delete_current();
        assert_eq!(g.items.len(), 1);
        assert_eq!(g.current().map(|e| e.name.as_str()), Some("vieille.png"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
