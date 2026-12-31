//! Les lettres lisses de l'interface, ses icones et ses coins ronds. Chaque dessin est calcule a la taille exacte ou il se montre, une
//! fois, et range dans une page de la carte graphique (`shader.wgsl`, `lettres`) : rien n'est etire, tout reste net a toutes les echelles.
//! La police est Inter (Rasmus Andersson, licence SIL Open Font 1.1, voir `police/inter-OFL.txt`) ; elle n'a pas de japonais : ces
//! signes-la gardent la police a points du jeu (`atlas::glyph`).
use ab_glyph::{Font, FontRef, PxScale, ScaleFont, VariableFont};
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

/// Le cote de la page, en pixels.
pub const PAGE: usize = 2048;
/// Ce que l'on ajoute a la coordonnee v pour dire au shader de lire cette page plutot que l'atlas.
pub const V: f32 = 64.0;

static INTER: &[u8] = include_bytes!("police/inter.ttf");
/// Les graisses : le texte, les boutons et les titres de rubrique, les grands titres.
const GRAISSES: [f32; 3] = [520.0, 680.0, 820.0];

/// Un dessin de la page : ou il est (u, v), sa taille, son decalage depuis la plume (en pixels de l'ecran).
#[derive(Clone, Copy, Default)]
pub struct Case {
    pub uv: [f32; 4],
    pub w: f32,
    pub h: f32,
    pub ox: f32,
    pub oy: f32,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Cle {
    /// Le signe, sa taille, sa graisse, le quart de pixel ou il tombe.
    Lettre(char, u16, u8, u8),
    /// Le quart de disque en haut a gauche, de ce rayon.
    Coin(u16),
    /// Le meme, evide : son epaisseur en quarts de pixel.
    Arc(u16, u8),
    /// Le meme, qui s'efface vers son bord.
    Ombre(u16),
    Icone(Icone, u16),
    /// Un dessin de neuf points de cote, d'apres ce qu'il est : tout, ou sa partie claire.
    Dessin(u64, bool, u16),
}

struct Casse {
    fontes: [FontRef<'static>; 3],
    px: Vec<u8>,
    /// Ou en est la rangee : son x, son y, sa hauteur.
    ou: (usize, usize, usize),
    cases: HashMap<Cle, Case>,
    larges: HashMap<(char, u8), Option<f32>>,
    /// Les rangees de pixels a envoyer.
    sale: Option<(usize, usize)>,
}

static CASSE: LazyLock<Mutex<Casse>> = LazyLock::new(|| {
    let fontes = GRAISSES.map(|g| {
        let mut f = FontRef::try_from_slice(INTER).expect("la police Inter");
        f.set_variation(b"wght", g);
        f.set_variation(b"opsz", 18.0);
        f
    });
    Mutex::new(Casse { fontes, px: vec![0; PAGE * PAGE], ou: (1, 1, 0), cases: HashMap::new(), larges: HashMap::new(), sale: None })
});

fn casse() -> std::sync::MutexGuard<'static, Casse> {
    CASSE.lock().unwrap_or_else(|e| e.into_inner())
}

impl Casse {
    /// Fait un dessin de `w` sur `h` pixels, s'il ne l'est pas deja.
    fn case(&mut self, cle: Cle, w: usize, h: usize, (ox, oy): (f32, f32), point: impl Fn(usize, usize) -> f32) -> Case {
        let (mut x, mut y, mut haut) = self.ou;
        if x + w + 1 > PAGE {
            (x, y, haut) = (1, y + haut + 1, 0);
        }
        if y + h + 1 > PAGE || w + 2 > PAGE {
            // Pleine : ce qui sert encore y reviendra a l'image suivante.
            self.cases.clear();
            (x, y, haut) = (1, 1, 0);
            if h + 2 > PAGE || w + 2 > PAGE {
                return Case::default();
            }
        }
        for j in 0..=h {
            for i in 0..=w {
                self.px[(y + j) * PAGE + x + i] = if i < w && j < h { (point(i, j).clamp(0.0, 1.0) * 255.0 + 0.5) as u8 } else { 0 };
            }
        }
        self.ou = (x + w + 1, y, haut.max(h));
        self.sale = Some(self.sale.map_or((y, y + h + 1), |s| (s.0.min(y), s.1.max(y + h + 1))));
        let n = PAGE as f32;
        let c = Case { uv: [x as f32 / n, V + y as f32 / n, (x + w) as f32 / n, V + (y + h) as f32 / n], w: w as f32, h: h as f32, ox, oy };
        self.cases.insert(cle, c);
        c
    }

    /// L'avance d'un signe pour un corps d'un pixel ; rien si la police ne l'a pas.
    fn large(&mut self, ch: char, g: u8) -> Option<f32> {
        let f = &self.fontes[g as usize];
        *self.larges.entry((ch, g)).or_insert_with(|| {
            let id = f.glyph_id(ch);
            (id.0 != 0).then(|| f.as_scaled(PxScale::from(100.0)).h_advance(id) / 100.0 * CORPS)
        })
    }

    fn lettre(&mut self, ch: char, corps: u16, g: u8, quart: u8) -> Case {
        let cle = Cle::Lettre(ch, corps, g, quart);
        if let Some(c) = self.cases.get(&cle) {
            return *c;
        }
        let f = self.fontes[g as usize].clone();
        let glyphe = f.glyph_id(ch).with_scale_and_position(PxScale::from(corps as f32 * CORPS), ab_glyph::point(quart as f32 / 4.0, 0.0));
        let Some(o) = f.outline_glyph(glyphe) else {
            self.cases.insert(cle, Case::default());
            return Case::default();
        };
        let b = o.px_bounds();
        let (w, h) = (b.width() as usize, b.height() as usize);
        let mut trame = vec![0.0f32; w * h];
        o.draw(|x, y, c| trame[y as usize * w + x as usize] = c);
        self.case(cle, w, h, (b.min.x, b.min.y), |x, y| trame[y * w + x])
    }
}

/// Le corps d'ab_glyph va du haut des accents au bas des jambages : celui de l'imprimeur est plus petit.
const CORPS: f32 = 1.21;
/// La hauteur d'une capitale, pour un corps d'un pixel.
pub const CAPITALE: f32 = 0.727;

/// Un signe pret a poser : son dessin, s'il en a un ici.
pub enum Signe {
    Lisse(Case),
    /// La police ne l'a pas : la police a points le dessine.
    Points,
}

/// Compose une ligne : pour chaque signe, sa place depuis le debut de la ligne et son dessin. `points` donne l'avance d'un signe que la
/// police n'a pas. Rend la largeur.
pub fn composer(texte: &str, corps: u16, graisse: u8, x: f32, points: impl Fn(char) -> f32, mut poser: impl FnMut(f32, char, Signe)) -> f32 {
    let mut c = casse();
    let mut plume = x;
    for ch in texte.chars() {
        match c.large(ch, graisse) {
            Some(l) => {
                if !ch.is_whitespace() {
                    let quart = if corps < 26 { ((plume - plume.floor()) * 4.0) as u8 } else { 0 };
                    let d = c.lettre(ch, corps, graisse, quart);
                    poser(plume.floor(), ch, Signe::Lisse(d));
                }
                plume += l * corps as f32;
            }
            None => {
                poser(plume.floor(), ch, Signe::Points);
                plume += points(ch);
            }
        }
    }
    plume - x
}

pub fn largeur(texte: &str, corps: u16, graisse: u8, points: impl Fn(char) -> f32) -> f32 {
    let mut c = casse();
    texte.chars().map(|ch| c.large(ch, graisse).map_or_else(|| points(ch), |l| l * corps as f32)).sum()
}

fn rond(r: u16, cle: Cle, part: impl Fn(f32) -> f32) -> Case {
    let mut c = casse();
    if let Some(x) = c.cases.get(&cle) {
        return *x;
    }
    let k = r as f32;
    c.case(cle, r as usize, r as usize, (0.0, 0.0), |x, y| part(((k - x as f32 - 0.5).powi(2) + (k - y as f32 - 0.5).powi(2)).sqrt()))
}
/// Le coin en haut a gauche d'un rectangle arrondi.
pub fn coin(r: u16) -> Case {
    rond(r, Cle::Coin(r), |d| r as f32 - d + 0.5)
}
pub fn arc(r: u16, epais: f32) -> Case {
    rond(r, Cle::Arc(r, (epais * 4.0) as u8), |d| (r as f32 - d + 0.5).min(d - (r as f32 - epais) + 0.5))
}
pub fn ombre(r: u16) -> Case {
    rond(r, Cle::Ombre(r), |d| (1.0 - d / r as f32).max(0.0).powi(2))
}

/// Les traits d'une icone, sur vingt-quatre points de cote ; le trait en fait deux.
enum Trait {
    /// Une ligne brisee.
    L(&'static [(f32, f32)]),
    /// Un cercle.
    C(f32, f32, f32),
    /// Un arc de cercle, d'un angle a l'autre (en degres, dans le sens des aiguilles depuis la droite).
    A(f32, f32, f32, f32, f32),
    /// Un disque plein.
    D(f32, f32, f32),
    /// Une forme pleine, sans creux.
    P(&'static [(f32, f32)]),
}
use Trait::*;

macro_rules! icones {
    ($($nom:ident : $traits:expr;)*) => {
        #[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
        pub enum Icone { $($nom),* }
        #[cfg(test)]
        const ICONES: &[Icone] = &[$(Icone::$nom),*];
        impl Icone {
            fn traits(self) -> &'static [Trait] {
                match self { $(Icone::$nom => { const T: &[Trait] = &$traits; T })* }
            }
        }
    };
}
icones! {
    Jouer: [P(&[(7.0, 4.0), (20.0, 12.0), (7.0, 20.0)])];
    Amis: [C(9.0, 8.0, 3.5), A(9.0, 20.5, 6.5, 180.0, 360.0), A(16.0, 8.0, 3.5, -80.0, 80.0), A(15.5, 20.5, 6.0, -70.0, 0.0)];
    Joueur: [C(12.0, 8.0, 4.0), A(12.0, 21.0, 7.5, 180.0, 360.0)];
    Reglages: [L(&[(3.0, 7.0), (12.5, 7.0)]), L(&[(18.5, 7.0), (21.0, 7.0)]), C(15.5, 7.0, 2.6), L(&[(3.0, 17.0), (5.5, 17.0)]), L(&[(11.5, 17.0), (21.0, 17.0)]), C(8.5, 17.0, 2.6)];
    Carte: [L(&[(3.0, 6.0), (9.0, 4.0), (15.0, 7.0), (21.0, 5.0), (21.0, 18.0), (15.0, 20.0), (9.0, 17.0), (3.0, 19.0), (3.0, 6.0)]), L(&[(9.0, 4.0), (9.0, 17.0)]), L(&[(15.0, 7.0), (15.0, 20.0)])];
    Repere: [A(12.0, 10.0, 6.5, 150.0, 390.0), L(&[(6.4, 13.2), (12.0, 21.0), (17.6, 13.2)]), D(12.0, 10.0, 2.2)];
    Globe: [C(12.0, 12.0, 9.0), L(&[(3.0, 12.0), (21.0, 12.0)]), L(&[(12.0, 3.0), (9.0, 7.0), (8.0, 12.0), (9.0, 17.0), (12.0, 21.0)]), L(&[(12.0, 3.0), (15.0, 7.0), (16.0, 12.0), (15.0, 17.0), (12.0, 21.0)])];
    Sac: [L(&[(5.0, 21.0), (5.0, 11.0), (7.0, 7.5), (17.0, 7.5), (19.0, 11.0), (19.0, 21.0), (5.0, 21.0)]), A(12.0, 7.0, 3.5, 180.0, 360.0), L(&[(5.0, 14.0), (19.0, 14.0)])];
    Atelier: [L(&[(4.0, 20.0), (13.0, 11.0)]), P(&[(9.5, 6.5), (13.0, 3.0), (21.0, 11.0), (17.5, 14.5)])];
    Livres: [L(&[(4.0, 4.0), (4.0, 20.0)]), L(&[(9.0, 4.0), (9.0, 20.0)]), L(&[(13.5, 5.0), (19.5, 19.5)])];
    Livre: [L(&[(12.0, 6.5), (8.0, 5.0), (3.0, 5.0), (3.0, 18.0), (8.0, 18.0), (12.0, 20.0), (16.0, 18.0), (21.0, 18.0), (21.0, 5.0), (16.0, 5.0), (12.0, 6.5)]), L(&[(12.0, 6.5), (12.0, 20.0)])];
    Loupe: [C(10.5, 10.5, 6.5), L(&[(15.5, 15.5), (21.0, 21.0)])];
    Croix: [L(&[(5.5, 5.5), (18.5, 18.5)]), L(&[(18.5, 5.5), (5.5, 18.5)])];
    Coche: [L(&[(4.5, 12.5), (9.5, 17.5), (19.5, 6.5)])];
    Plus: [L(&[(12.0, 4.5), (12.0, 19.5)]), L(&[(4.5, 12.0), (19.5, 12.0)])];
    Moins: [L(&[(4.5, 12.0), (19.5, 12.0)])];
    Gauche: [L(&[(15.0, 5.0), (8.0, 12.0), (15.0, 19.0)])];
    Droite: [L(&[(9.0, 5.0), (16.0, 12.0), (9.0, 19.0)])];
    Haut: [L(&[(5.0, 15.0), (12.0, 8.0), (19.0, 15.0)])];
    Bas: [L(&[(5.0, 9.0), (12.0, 16.0), (19.0, 9.0)])];
    Menu: [L(&[(4.0, 6.5), (20.0, 6.5)]), L(&[(4.0, 12.0), (20.0, 12.0)]), L(&[(4.0, 17.5), (20.0, 17.5)])];
    Accueil: [L(&[(3.0, 11.0), (12.0, 3.5), (21.0, 11.0)]), L(&[(5.5, 9.5), (5.5, 20.0), (18.5, 20.0), (18.5, 9.5)])];
    Image: [L(&[(3.0, 5.0), (21.0, 5.0), (21.0, 19.0), (3.0, 19.0), (3.0, 5.0)]), D(8.0, 9.5, 1.7), L(&[(3.5, 17.5), (9.0, 13.0), (12.5, 16.0), (16.0, 11.5), (20.5, 16.0)])];
    Film: [L(&[(3.0, 5.0), (21.0, 5.0), (21.0, 19.0), (3.0, 19.0), (3.0, 5.0)]), P(&[(10.0, 8.5), (16.0, 12.0), (10.0, 15.5)])];
    Coupe: [L(&[(7.0, 4.0), (17.0, 4.0), (17.0, 9.0), (15.0, 13.0), (12.0, 14.5), (9.0, 13.0), (7.0, 9.0), (7.0, 4.0)]), L(&[(7.0, 6.0), (3.5, 6.0), (4.5, 10.0), (7.5, 11.0)]), L(&[(17.0, 6.0), (20.5, 6.0), (19.5, 10.0), (16.5, 11.0)]), L(&[(12.0, 14.5), (12.0, 20.0)]), L(&[(8.0, 20.0), (16.0, 20.0)])];
    Courbe: [L(&[(4.0, 4.0), (4.0, 20.0), (20.0, 20.0)]), L(&[(8.0, 15.0), (12.0, 10.5), (15.0, 13.0), (20.0, 6.5)])];
    Extensions: [L(&[(4.0, 4.0), (10.0, 4.0), (10.0, 10.0), (4.0, 10.0), (4.0, 4.0)]), L(&[(4.0, 14.0), (10.0, 14.0), (10.0, 20.0), (4.0, 20.0), (4.0, 14.0)]), L(&[(14.0, 14.0), (20.0, 14.0), (20.0, 20.0), (14.0, 20.0), (14.0, 14.0)]), L(&[(17.0, 3.5), (17.0, 10.5)]), L(&[(13.5, 7.0), (20.5, 7.0)])];
    Cube: [L(&[(12.0, 3.0), (20.0, 7.5), (20.0, 16.5), (12.0, 21.0), (4.0, 16.5), (4.0, 7.5), (12.0, 3.0)]), L(&[(4.0, 7.5), (12.0, 12.0), (20.0, 7.5)]), L(&[(12.0, 12.0), (12.0, 21.0)])];
    Palette: [A(12.0, 12.0, 9.0, 60.0, 360.0), L(&[(21.0, 12.0), (19.0, 15.0), (15.0, 15.0), (14.5, 17.5), (16.5, 19.8)]), D(8.0, 10.0, 1.4), D(12.0, 7.5, 1.4), D(16.0, 10.0, 1.4)];
    Son: [P(&[(3.5, 9.0), (7.5, 9.0), (12.0, 5.0), (12.0, 19.0), (7.5, 15.0), (3.5, 15.0)]), A(12.5, 12.0, 3.8, -55.0, 55.0), A(12.5, 12.0, 7.8, -50.0, 50.0)];
    Clavier: [L(&[(2.5, 6.0), (21.5, 6.0), (21.5, 18.0), (2.5, 18.0), (2.5, 6.0)]), D(6.5, 10.0, 1.1), D(10.2, 10.0, 1.1), D(13.8, 10.0, 1.1), D(17.5, 10.0, 1.1), L(&[(8.0, 14.3), (16.0, 14.3)])];
    Manette: [L(&[(7.0, 7.0), (17.0, 7.0), (20.5, 10.0), (21.5, 17.0), (19.0, 18.5), (15.5, 15.0), (8.5, 15.0), (5.0, 18.5), (2.5, 17.0), (3.5, 10.0), (7.0, 7.0)]), D(8.0, 11.0, 1.4), D(16.0, 11.0, 1.4)];
    Ecran: [L(&[(3.0, 4.5), (21.0, 4.5), (21.0, 16.0), (3.0, 16.0), (3.0, 4.5)]), L(&[(12.0, 16.0), (12.0, 20.0)]), L(&[(8.0, 20.0), (16.0, 20.0)])];
    Etincelle: [L(&[(12.0, 3.0), (13.8, 10.2), (21.0, 12.0), (13.8, 13.8), (12.0, 21.0), (10.2, 13.8), (3.0, 12.0), (10.2, 10.2), (12.0, 3.0)])];
    Oeil: [L(&[(2.0, 12.0), (6.0, 7.8), (12.0, 5.8), (18.0, 7.8), (22.0, 12.0), (18.0, 16.2), (12.0, 18.2), (6.0, 16.2), (2.0, 12.0)]), C(12.0, 12.0, 2.8)];
    Bulle: [L(&[(3.5, 5.0), (20.5, 5.0), (20.5, 16.0), (11.0, 16.0), (6.5, 20.5), (6.5, 16.0), (3.5, 16.0), (3.5, 5.0)])];
    Cadenas: [L(&[(5.0, 11.0), (19.0, 11.0), (19.0, 20.5), (5.0, 20.5), (5.0, 11.0)]), L(&[(8.0, 11.0), (8.0, 8.0)]), L(&[(16.0, 11.0), (16.0, 8.0)]), A(12.0, 8.0, 4.0, 180.0, 360.0)];
    Disquette: [L(&[(4.0, 4.0), (16.5, 4.0), (20.0, 7.5), (20.0, 20.0), (4.0, 20.0), (4.0, 4.0)]), L(&[(8.0, 4.5), (8.0, 9.0), (15.0, 9.0), (15.0, 4.5)]), L(&[(8.0, 19.5), (8.0, 14.0), (16.0, 14.0), (16.0, 19.5)])];
    Corbeille: [L(&[(4.0, 7.0), (20.0, 7.0)]), L(&[(9.0, 7.0), (9.0, 4.0), (15.0, 4.0), (15.0, 7.0)]), L(&[(6.0, 7.0), (7.0, 20.5), (17.0, 20.5), (18.0, 7.0)])];
    Crayon: [L(&[(4.0, 20.0), (5.0, 15.5), (16.0, 4.5), (19.5, 8.0), (8.5, 19.0), (4.0, 20.0)])];
    Dossier: [L(&[(3.0, 5.5), (9.5, 5.5), (11.5, 8.0), (21.0, 8.0), (21.0, 19.0), (3.0, 19.0), (3.0, 5.5)])];
    Sortie: [L(&[(10.0, 4.0), (4.0, 4.0), (4.0, 20.0), (10.0, 20.0)]), L(&[(9.0, 12.0), (20.5, 12.0)]), L(&[(16.0, 7.5), (20.5, 12.0), (16.0, 16.5)])];
    Horloge: [C(12.0, 12.0, 9.0), L(&[(12.0, 7.0), (12.0, 12.0), (15.5, 14.0)])];
    Coeur: [D(8.0, 9.0, 4.7), D(16.0, 9.0, 4.7), P(&[(3.9, 11.2), (12.0, 7.0), (20.1, 11.2), (12.0, 20.6)])];
    Repas: [L(&[(6.0, 3.5), (6.0, 20.5)]), L(&[(3.2, 3.5), (3.2, 8.0), (6.0, 10.0), (8.8, 8.0), (8.8, 3.5)]), L(&[(17.0, 20.5), (17.0, 3.5), (14.0, 7.0), (14.0, 13.0), (17.0, 13.0)])];
    Goutte: [L(&[(12.0, 3.0), (7.2, 9.6)]), L(&[(12.0, 3.0), (16.8, 9.6)]), A(12.0, 14.0, 6.6, -42.0, 222.0)];
    Bouclier: [L(&[(12.0, 3.0), (20.0, 6.0), (19.5, 12.5), (16.5, 17.5), (12.0, 21.0), (7.5, 17.5), (4.5, 12.5), (4.0, 6.0), (12.0, 3.0)])];
    Eclair: [P(&[(14.0, 2.5), (4.5, 13.5), (11.5, 13.5)]), P(&[(10.0, 21.5), (19.5, 10.5), (12.5, 10.5)])];
    Reseau: [L(&[(5.0, 20.0), (5.0, 15.0)]), L(&[(12.0, 20.0), (12.0, 10.0)]), L(&[(19.0, 20.0), (19.0, 4.0)])];
    Recharger: [A(12.0, 12.0, 8.0, -20.0, 270.0), L(&[(12.0, 1.2), (15.6, 4.2), (12.0, 7.2)])];
    Etoile: [L(&[(12.0, 3.0), (14.7, 9.0), (21.0, 9.7), (16.3, 14.0), (17.6, 20.4), (12.0, 17.1), (6.4, 20.4), (7.7, 14.0), (3.0, 9.7), (9.3, 9.0), (12.0, 3.0)])];
}

fn au_trait((x, y): (f32, f32), t: &Trait) -> f32 {
    let segment = |a: (f32, f32), b: (f32, f32)| {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let k = (((x - a.0) * dx + (y - a.1) * dy) / (dx * dx + dy * dy).max(1e-6)).clamp(0.0, 1.0);
        ((x - a.0 - dx * k).powi(2) + (y - a.1 - dy * k).powi(2)).sqrt()
    };
    match t {
        L(l) => l.windows(2).map(|w| segment(w[0], w[1])).fold(f32::MAX, f32::min) - 1.0,
        C(cx, cy, r) => (((x - cx).powi(2) + (y - cy).powi(2)).sqrt() - r).abs() - 1.0,
        D(cx, cy, r) => ((x - cx).powi(2) + (y - cy).powi(2)).sqrt() - r,
        A(cx, cy, r, a, b) => {
            let bout = |d: f32| (cx + r * d.to_radians().cos(), cy + r * d.to_radians().sin());
            let d = ((y - cy).atan2(x - cx).to_degrees() - a).rem_euclid(360.0);
            if d <= b - a {
                return (((x - cx).powi(2) + (y - cy).powi(2)).sqrt() - r).abs() - 1.0;
            }
            segment(bout(*a), bout(*a)).min(segment(bout(*b), bout(*b))) - 1.0
        }
        P(l) => {
            let bord = (0..l.len()).map(|i| segment(l[i], l[(i + 1) % l.len()])).fold(f32::MAX, f32::min);
            let mut dedans = false;
            for i in 0..l.len() {
                let (a, b) = (l[i], l[(i + 1) % l.len()]);
                if (a.1 > y) != (b.1 > y) && x < (b.0 - a.0) * (y - a.1) / (b.1 - a.1) + a.0 {
                    dedans = !dedans;
                }
            }
            // Ses coins sont a peine arrondis.
            (if dedans { -bord } else { bord }) - 0.6
        }
    }
}

/// Une icone, de `cote` pixels.
pub fn icone(quoi: Icone, cote: u16) -> Case {
    let cle = Cle::Icone(quoi, cote);
    let mut c = casse();
    if let Some(x) = c.cases.get(&cle) {
        return *x;
    }
    let k = 24.0 / cote.max(1) as f32;
    c.case(cle, cote as usize, cote as usize, (0.0, 0.0), |x, y| {
        let p = ((x as f32 + 0.5) * k, (y as f32 + 0.5) * k);
        0.5 - quoi.traits().iter().map(|t| au_trait(p, t)).fold(f32::MAX, f32::min) / k
    })
}

/// Un petit dessin de neuf points de cote, sans ses marches : ses points se fondent en traits. `clair` : les `#` seuls ; sinon, tout.
pub fn dessin(d: &[&'static str; 9], clair: bool, cote: u16) -> Case {
    let n = d.iter().flat_map(|l| l.bytes()).fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3));
    let cle = Cle::Dessin(n, clair, cote);
    let mut c = casse();
    if let Some(x) = c.cases.get(&cle) {
        return *x;
    }
    let k = 9.0 / cote.max(1) as f32;
    // Ce que pese un point a cette distance, le long d'un axe.
    let part = |d: f32| {
        let q = |x: f32| 1.0 / (1.0 + (-3.1 * x).exp());
        q(d + 0.5) - q(d - 0.5)
    };
    // Aux petites tailles, le dessin d'origine tombe juste sur les pixels.
    let net = (cote as f32 / 9.0).min(3.0) * 1.15;
    c.case(cle, cote as usize, cote as usize, (0.0, 0.0), |x, y| {
        let p = ((x as f32 + 0.5) * k, (y as f32 + 0.5) * k);
        let mut f = 0.0;
        for j in 0..9usize {
            let py = part(p.1 - j as f32 - 0.5);
            for (i, z) in d[j].bytes().enumerate() {
                if z == b'#' || z == b'o' && !clair {
                    f += py * part(p.0 - i as f32 - 0.5);
                }
            }
        }
        0.5 + (f - 0.33) * net * 1.6
    })
}

/// Ce qui a change dans la page depuis la derniere image : la premiere rangee, et les pixels des rangees.
pub fn a_envoyer() -> Option<(usize, Vec<u8>)> {
    let mut c = casse();
    let (a, b) = c.sale.take()?;
    let b = b.min(PAGE);
    Some((a, c.px[a * PAGE..b * PAGE].to_vec()))
}
/// La carte graphique vient de naitre : tout est a envoyer.
pub fn tout_renvoyer() {
    let mut c = casse();
    let bas = (c.ou.1 + c.ou.2 + 1).min(PAGE);
    c.sale = Some((0, bas));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Tout ce que l'interface ecrit en francais et en anglais a son dessin ; la capitale fait la hauteur dite.
    #[test]
    fn la_police_a_nos_signes() {
        let points = |_| 0.0;
        for ch in ('!'..='~').chain("éèêëàâäùûüîïôöçœæÉÈÀÇŒ«»“”‘’–—…·×÷±°²³µ€→←↑↓✓≤≥ōūāīē№♪".chars()) {
            assert!(largeur(&ch.to_string(), 20, 0, points) > 0.0, "{ch}");
        }
        assert!(largeur("日", 20, 0, points) == 0.0);
        let mut c = casse();
        let h = c.lettre('H', 100, 0, 0);
        assert!((h.h - 100.0 * CAPITALE).abs() < 2.0 && (h.oy + h.h).abs() < 1.5, "{} {}", h.h, h.oy);
    }

    /// Chaque icone laisse de l'encre et ne touche pas trop ses bords ; une page pleine recommence.
    #[test]
    fn les_icones_et_la_page() {
        for i in ICONES {
            let d = icone(*i, 48);
            let c = casse();
            let (x, y) = ((d.uv[0] * PAGE as f32) as usize, ((d.uv[1] - V) * PAGE as f32) as usize);
            let encre: usize = (0..48 * 48).filter(|k| c.px[(y + k / 48) * PAGE + x + k % 48] > 128).count();
            assert!((120..1500).contains(&encre), "{i:?} : {encre}");
        }
        for r in 8..400 {
            assert!(ombre(r).w > 0.0);
        }
        assert!(a_envoyer().is_some_and(|(y, px)| px.len() % PAGE == 0 && y + px.len() / PAGE <= PAGE));
    }
}
