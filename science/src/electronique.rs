//! L'electronique : ce que font une jonction, une couche mince entre deux autres, une grille sur son oxyde, un filament chaud dans le
//! vide, un eclateur. Rien n'a de nom ici : `composants` lit ces effets dans la forme et les matieres d'une piece, et ce fichier
//! en donne les courants. `circuit` les fait vivre dans le temps, du milliardieme de seconde a la seconde.
//!
//! Chaque composant dit le courant qui entre par chacune de ses bornes, et sa pente ; leurs constantes viennent du dopage, des
//! epaisseurs et des aires (equations de Shockley, d'Ebers et Moll, de Gummel, d'Enz et Krummenacher, de Child et Langmuir, de
//! Richardson, de Mayr et Cassie).
use crate::matieres::Semi;
use crate::unites::KB_E;

pub mod circuit;
pub mod composants;
pub mod ondes;

/// La charge d'un electron (C), la permittivite du vide (F/m).
pub const Q: f64 = 1.602_176_634e-19;
pub const EPS0: f64 = 8.854_187_812_8e-12;
/// Le plus de bornes qu'a un composant.
pub const BORNES: usize = 6;

/// L'exponentielle, droite au-dela de quarante : un essai trop haut ne deborde pas.
fn expo(x: f64) -> (f64, f64) {
    if x < 40.0 {
        let e = x.exp();
        (e, e)
    } else {
        let e = 40f64.exp();
        (e * (x - 39.0), e)
    }
}

impl Semi {
    /// Le carre des porteurs du materiau, a cette temperature (1/m6).
    pub fn ni2(&self, t: f64) -> f64 {
        self.ni * self.ni * self.serre * (t / 300.0).powi(3) * (self.bande / KB_E * (1.0 / 300.0 - 1.0 / t)).exp()
    }
    /// Jusqu'ou un porteur minoritaire diffuse avant de disparaitre (m).
    pub fn portee(&self) -> f64 {
        (self.diffusion * self.vie).sqrt()
    }
    pub fn fort(&self) -> bool {
        self.dopage > 1e24
    }
    /// L'ecart du niveau de Fermi au milieu de la bande (V).
    fn fermi(&self, t: f64) -> f64 {
        KB_E * t * (self.dopage * self.dopage / (self.ni2(t) / self.serre)).ln().max(0.1) * 0.5
    }
}

/// Le potentiel que se donne une jonction (V).
fn diffusion(a: &Semi, b: &Semi, t: f64) -> f64 {
    (KB_E * t * (a.dopage * b.dopage / (a.ni2(t) / a.serre)).ln()).clamp(0.05, a.bande)
}

/// La tension inverse ou une jonction cede (V) : le cote le moins dope tient le champ (Sze). Tres dopee, elle passe par effet
/// Zener, vers quatre volts.
pub fn claquage(a: &Semi, b: &Semi) -> f64 {
    let n = a.dopage * b.dopage / (a.dopage + b.dopage);
    (60.0 * (a.bande / 1.1).powf(1.5) * (n / 1e22).powf(-0.75)).max(4.0 * a.bande / 1.12)
}

/// Un contact qui redresse : du P (ou un metal) contre du N. La borne 0 est du cote par ou le courant entre bien.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Jonction {
    /// Le courant de saturation a 300 K (A), et ce qui se recombine dans la barriere (A).
    pub is: f64,
    pub ir: f64,
    /// Sa bande ou sa barriere (eV), et la puissance de la temperature qui va avec.
    pub bande: f64,
    pub puissance: i32,
    pub claque: f64,
    /// Sa capacite sans tension (F), son potentiel (V), et le temps que les charges y restent (s).
    pub cj: f64,
    pub vbi: f64,
    pub transit: f64,
}

impl Jonction {
    /// Du P (`p`) contre du N (`n`), sur cette aire (m2). `partagee` : la part de l'aire ou une couche mince `mince` (m) fait un
    /// transistor : ce qui la traverse se compte la-bas.
    pub fn pn(p: &Semi, n: &Semi, aire: f64, partage: [f64; 2]) -> Jonction {
        let t = 300.0;
        let j = |s: &Semi, part: f64| Q * s.ni2(t) * s.diffusion / (s.dopage * s.portee()) * aire * (1.0 - part);
        let vbi = diffusion(p, n, t);
        let leger = p.dopage * n.dopage / (p.dopage + n.dopage);
        let large = (2.0 * p.epsilon * EPS0 * vbi / (Q * leger)).sqrt();
        let vie = if p.dopage < n.dopage { p.vie } else { n.vie };
        Jonction { is: j(p, partage[0]) + j(n, partage[1]), ir: Q * p.ni * large / (2.0 * vie) * aire * 0.1, bande: p.bande, puissance: 3, claque: claquage(p, n), cj: p.epsilon * EPS0 * aire / large, vbi, transit: 0.1 * vie }
    }
    /// Un metal contre un semi-conducteur peu dope : la barriere de Schottky, sans charges stockees.
    pub fn schottky(s: &Semi, aire: f64) -> Jonction {
        let t = 300.0;
        let phi = s.barriere;
        let vbi = (phi - 0.2).max(0.1);
        let large = (2.0 * s.epsilon * EPS0 * vbi / (Q * s.dopage)).sqrt();
        Jonction { is: 1.1e6 * t * t * (-phi / (KB_E * t)).exp() * aire, ir: 0.0, bande: phi, puissance: 2, claque: 0.5 * (60.0 * (s.bande / 1.1).powf(1.5) * (s.dopage / 1e22).powf(-0.75)).max(4.0), cj: s.epsilon * EPS0 * aire / large, vbi, transit: 0.0 }
    }
    /// Ce qui redresse entre ces deux-la : du P (`a`) contre du N, ou un metal contre l'un des deux.
    pub fn entre(a: Option<&Semi>, b: Option<&Semi>, aire: f64, partage: [f64; 2]) -> Jonction {
        match (a, b) {
            (Some(p), Some(n)) => Jonction::pn(p, n, aire, partage),
            (Some(s), None) | (None, Some(s)) => Jonction::schottky(s, aire),
            (None, None) => unreachable!("deux metaux ne redressent pas"),
        }
    }
    /// En combien de volts son claquage s'installe.
    fn raideur(&self) -> f64 {
        0.05 + 0.004 * self.claque
    }
    /// Le courant et sa pente, sous cette tension.
    pub fn courant(&self, v: f64, t: f64) -> (f64, f64) {
        let vt = KB_E * t;
        let (mut i, mut g) = self.direct(v, t);
        if self.ir > 0.0 {
            let (e, d) = expo(v / (2.0 * vt));
            let ir = self.ir * self.chaud(t).sqrt();
            i += ir * (e - 1.0);
            g += ir * d / (2.0 * vt);
        }
        // Au-dela du claquage, elle conduit a l'envers : un millampere au seuil.
        let large = self.raideur();
        let (e, d) = expo(-(v + self.claque) / large);
        (i - 1e-3 * e, g + 1e-3 * d / large)
    }
    /// Sa charge sous cette tension (C), et sa capacite (F) : la barriere, et les porteurs en chemin.
    pub fn charge(&self, v: f64, t: f64) -> (f64, f64) {
        let demi = 0.5 * self.vbi;
        let (q, c) = if v < demi {
            let r = (1.0 - v / self.vbi).sqrt();
            (2.0 * self.cj * self.vbi * (1.0 - r), self.cj / r)
        } else {
            let (c, w) = (self.cj * std::f64::consts::SQRT_2, v - demi);
            (2.0 * self.cj * self.vbi * (1.0 - 0.5f64.sqrt()) + c * (w + w * w / (2.0 * self.vbi)), c * (1.0 + w / self.vbi))
        };
        if self.transit == 0.0 || v < -0.2 {
            return (q, c);
        }
        let (i, g) = self.direct(v, t);
        (q + self.transit * i, c + self.transit * g)
    }
    /// Ce qui la traverse dans le bon sens.
    fn direct(&self, v: f64, t: f64) -> (f64, f64) {
        let vt = KB_E * t;
        let (e, d) = expo(v / vt);
        let is = self.is * self.chaud(t);
        (is * (e - 1.0), is * d / vt)
    }
    /// De combien la chaleur multiplie son courant de saturation.
    fn chaud(&self, t: f64) -> f64 {
        (t / 300.0).powi(self.puissance) * (self.bande / KB_E * (1.0 / 300.0 - 1.0 / t)).exp()
    }
}

/// Une couche mince d'un type entre deux de l'autre : ce que l'une injecte, l'autre le ramasse. Bornes : collecteur, base, emetteur ;
/// rien ne distingue les deux bouts.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bipolaire {
    /// +1 : une base P (NPN) ; -1 : une base N (PNP).
    pub sens: f64,
    pub aire: f64,
    /// L'epaisseur de la base (m), sa matiere, et le dopage de chaque bout (collecteur, emetteur).
    pub large: f64,
    pub base: Semi,
    pub bouts: [f64; 2],
}

impl Bipolaire {
    /// Le courant de transport et celui qui se perd dans la base, a cette temperature (A).
    fn saturations(&self, t: f64) -> (f64, f64) {
        let l = self.base.portee();
        let x = self.large / l;
        let j = Q * self.aire * self.base.diffusion * self.base.ni2(t) / (self.base.dopage * l);
        (j / x.sinh().max(1e-12), j * (0.5 * x).tanh())
    }
    /// Ce que le collecteur donne pour un ampere de base, quand l'emetteur a ce dopage : pour l'atelier.
    pub fn gain(&self, emetteur: &Semi) -> f64 {
        let (is, ib) = self.saturations(300.0);
        let arriere = Q * self.aire * emetteur.diffusion * emetteur.ni2(300.0) / (emetteur.dopage * emetteur.portee());
        is / (ib + arriere)
    }
    /// Ce qui reste de la base, une fois les deux barrieres faites : sa part, et sa pente avec chaque tension.
    fn reste(&self, vbe: f64, vbc: f64, t: f64) -> (f64, [f64; 2]) {
        let na = self.base.dopage;
        let vbi = KB_E * t * (na * self.bouts[0] / (self.base.ni * self.base.ni)).ln().max(2.0);
        let k = |n: f64| 2.0 * self.base.epsilon * EPS0 / (Q * na) * n / (na + n);
        let x = |v: f64, n: f64| {
            let u = (vbi - v).max(0.05 * vbi);
            let w = (k(n) * u).sqrt();
            (w, if vbi - v > 0.05 * vbi { 0.5 * w / u } else { 0.0 })
        };
        let ((we, de), (wc, dc)) = (x(vbe, self.bouts[1]), x(vbc, self.bouts[0]));
        let r = (self.large - we - wc) / self.large;
        // Les deux barrieres se touchent : la base est percee.
        if r < 0.02 { (0.02, [0.0; 2]) } else { (r, [de / self.large, dc / self.large]) }
    }
    fn courants(&self, v: &[f64], t: f64, i: &mut [f64], j: &mut [f64]) {
        let (s, vt) = (self.sens, KB_E * t);
        let (vbe, vbc) = (s * (v[1] - v[2]), s * (v[1] - v[0]));
        let ((ef, df), (er, dr)) = (expo(vbe / vt), expo(vbc / vt));
        let (is, ib) = self.saturations(t);
        let (w, dw) = self.reste(vbe, vbc, t);
        // Au-dela d'un certain courant, les porteurs injectes sont plus nombreux que ceux de la base (Webster).
        let genou = Q * self.aire * self.base.diffusion * self.base.dopage / self.large;
        let plein = 4.0 * is * (ef - 1.0).max(0.0).max(er - 1.0) / genou;
        let racine = (1.0 + plein.max(0.0)).sqrt();
        let qb = 0.5 * (1.0 + racine);
        let brut = is * (ef - er) / w;
        let it = brut / qb;
        let dq = |d: f64, mien: bool| if mien && plein > 0.0 { is * 4.0 * d / vt / genou / (4.0 * racine) } else { 0.0 };
        let avant = ef >= er;
        let gf = is * df / vt / w / qb - it / qb * dq(df, avant) - it / w * dw[0];
        let gr = is * dr / vt / w / qb + it / qb * dq(dr, !avant) + it / w * dw[1];
        let (be, bc) = (ib * (ef - 1.0), ib * (er - 1.0));
        let (gbe, gbc) = (ib * df / vt, ib * dr / vt);
        i[0] = s * (it - bc);
        i[2] = -s * (it + be);
        i[1] = s * (be + bc);
        // Les pentes : d/dvbe et d/dvbc de chaque courant, puis vers les trois bornes (le signe se simplifie).
        let par = [(gf, -gr - gbc), (gbe, gbc), (-gf - gbe, gr)];
        for (k, (e, c)) in par.into_iter().enumerate() {
            j[k * 3] = -c;
            j[k * 3 + 1] = e + c;
            j[k * 3 + 2] = -e;
        }
    }
    /// Les porteurs en transit dans la base, quand une de ses jonctions est a cette tension : leur charge (C) et sa pente (F).
    fn charge(&self, v: f64, t: f64) -> (f64, f64) {
        let (vt, na) = (KB_E * t, self.base.dopage);
        let (e, d) = expo(v / vt);
        let x = 4.0 * self.base.ni2(t) / (na * na);
        let r = (1.0 + x * e).sqrt();
        let k = Q * self.aire * self.large * 0.25 * na;
        (k * (r - 1.0), k * 0.5 * x * d / vt / r)
    }
}

/// Une grille au-dessus d'une couche d'isolant, sur du silicium peu dope : elle y attire un canal entre deux zones de l'autre type.
/// Bornes : drain, grille, source, corps.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Champ {
    /// +1 : un canal d'electrons (corps P) ; -1 : un canal de trous.
    pub sens: f64,
    pub corps: Semi,
    /// La capacite de l'isolant (F/m2), le travail de sortie de la grille (eV), l'aire couverte (m2).
    pub cox: f64,
    pub sortie: f64,
    pub aire: f64,
    /// La largeur du canal sur sa longueur.
    pub forme: f64,
}

impl Champ {
    /// La tension de grille ou le canal s'ouvre, et ce que le corps lui oppose (V).
    pub fn seuil(&self, t: f64) -> (f64, f64) {
        let f = self.corps.fermi(t);
        let gamma = (2.0 * Q * self.corps.epsilon * EPS0 * self.corps.dopage).sqrt() / self.cox;
        // Le silicium : 4,05 eV d'affinite.
        let plate = self.sortie - (4.05 + 0.5 * self.corps.bande + self.sens * f);
        (self.sens * plate + 2.0 * f + gamma * (2.0 * f).sqrt(), 1.0 + gamma / (2.0 * (2.0 * f).sqrt()))
    }
    /// Ce que vaut son canal (A/V2).
    pub fn beta(&self) -> f64 {
        self.corps.sous_grille * self.cox * self.forme
    }
    fn courants(&self, v: &[f64], t: f64, i: &mut [f64], j: &mut [f64]) {
        let (s, vt) = (self.sens, KB_E * t);
        let (seuil, n) = self.seuil(t);
        let (vd, vg, vs) = (s * (v[0] - v[3]), s * (v[1] - v[3]), s * (v[2] - v[3]));
        let vp = (vg - seuil) / n;
        // F(u) = ln2(1 + e^(u/2)) : du courant sous le seuil a la pleine conduction, sans marche.
        let f = |u: f64| {
            let x = 0.5 * u;
            let (l, d) = if x > 40.0 { (x, 1.0) } else { (x.exp().ln_1p(), 1.0 / (1.0 + (-x).exp())) };
            (l * l, l * d)
        };
        let k = 2.0 * n * self.beta() * (t / 300.0).powf(-1.5) * vt * vt;
        let ((fs, ds), (fd, dd)) = (f((vp - vs) / vt), f((vp - vd) / vt));
        let id = k * (fs - fd);
        i[0] = s * id;
        i[2] = -s * id;
        (i[1], i[3]) = (0.0, 0.0);
        let (gg, gd, gs) = (k * (ds - dd) / (vt * n), k * dd / vt, -k * ds / vt);
        let gb = -(gg + gd + gs);
        for (c, g) in [gd, gg, gs, gb].into_iter().enumerate() {
            j[c] = g;
            j[4 + c] = 0.0;
            j[8 + c] = -g;
            j[12 + c] = 0.0;
        }
    }
}

/// Un filament dans le vide, et les conducteurs qui l'entourent : chaud, il lance des electrons que les autres attirent ou
/// repoussent. Bornes : les deux bouts du filament, puis chaque electrode.
#[derive(Clone, Debug, PartialEq)]
pub struct Lampe {
    /// L'aire qui emet (m2) et le travail de sortie (eV).
    pub aire: f64,
    pub sortie: f64,
    /// Le courant que la charge d'espace laisse passer sous un volt (A/V^1,5), et la part de chaque electrode dans le champ que voit
    /// le filament.
    pub perveance: f64,
    pub influence: Vec<f64>,
    /// La part des electrons que chaque electrode arrete, si toutes tirent autant.
    pub arrete: Vec<f64>,
    /// Les capacites avec le filament (F).
    pub capas: Vec<f64>,
}

impl Lampe {
    /// Le plus que le filament puisse emettre (A) : la loi de Richardson, avec la constante du tungstene.
    pub fn emission(&self, t: f64) -> f64 {
        6.02e5 * t * t * (-self.sortie / (KB_E * t)).exp() * self.aire
    }
    fn courants(&self, v: &[f64], t: f64, i: &mut [f64], j: &mut [f64]) {
        let m = self.influence.len();
        let n = m + 2;
        i[..n].fill(0.0);
        j[..n * n].fill(0.0);
        let max = self.emission(t);
        if max < 1e-12 {
            return;
        }
        let k = 0.5 * (v[0] + v[1]);
        let u: f64 = (0..m).map(|a| self.influence[a] * (v[2 + a] - k)).sum();
        // Les electrons partent avec un peu d'elan : un cinquieme de volt a 2 300 K.
        let s = 2.0 * KB_E * t;
        let x = u / s;
        let (doux, pente) = if x > 40.0 { (u, 1.0) } else { (s * x.exp().ln_1p(), 1.0 / (1.0 + (-x).exp())) };
        let ic = self.perveance * doux.powf(1.5);
        let dic = 1.5 * self.perveance * doux.sqrt() * pente;
        // Le plus petit des deux, sans angle.
        let r = (ic / max).powi(3);
        let total = ic / (1.0 + r).cbrt();
        let dtotal = dic / (1.0 + r).powf(4.0 / 3.0);
        // Qui les ramasse : ce qui est positif, selon ce qu'il montre.
        let tire = |a: usize| {
            let x = v[2 + a] - k;
            let y = (x * x + 0.04).sqrt();
            let p = 0.5 * (x + y);
            (self.arrete[a] * p.sqrt(), self.arrete[a] * 0.25 * (1.0 + x / y) / p.sqrt().max(1e-6))
        };
        let l: Vec<(f64, f64)> = (0..m).map(tire).collect();
        let somme: f64 = l.iter().map(|x| x.0).sum::<f64>().max(1e-12);
        for a in 0..m {
            let part = l[a].0 / somme;
            i[2 + a] = total * part;
            for b in 0..m {
                let d = dtotal * self.influence[b] * part + total * (if a == b { l[a].1 / somme } else { 0.0 } - l[a].0 * l[b].1 / (somme * somme));
                j[(2 + a) * n + 2 + b] = d;
                for c in 0..2 {
                    j[(2 + a) * n + c] -= 0.5 * d;
                }
            }
        }
        for c in 0..2 {
            i[c] = -0.5 * total;
            for b in 0..n {
                j[c * n + b] = -0.5 * (0..m).map(|a| j[(2 + a) * n + b]).sum::<f64>();
            }
        }
    }
}

/// Un isolant mince qui peut ceder : une etincelle s'y maintient, plus ou moins conductrice. Bornes : les deux electrodes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Eclateur {
    /// La tension qui l'amorce (V), et son epaisseur (m).
    pub amorce: f64,
    pub epais: f64,
    /// L'aire de ses electrodes (m2).
    pub aire: f64,
    /// Sa conductance (S).
    pub g: f64,
}

/// La conductance d'une etincelle qui nait, et celle d'un air redevenu isolant (S).
const NAIT: f64 = 1e-2;
const MORT: f64 = 1e-9;
/// Le temps que met une etincelle a s'ouvrir, puis a s'eteindre (s).
const OUVRE: f64 = 3e-8;
const ETEINT: f64 = 3e-6;

impl Eclateur {
    /// Une lame d'air de cette epaisseur, a cette pression (Pa) : la courbe de Paschen, pour des electrodes plates.
    pub fn air(epais: f64, aire: f64, pression: f64) -> Eclateur {
        let d = epais * 100.0 * pression / 101_325.0;
        Eclateur { amorce: (1e3 * (24.4 * d + 6.53 * d.sqrt())).max(330.0), epais, aire, g: MORT }
    }
    /// Ce que devient l'etincelle au bout de `dt`, sous ce courant (A) : peu alimentee, elle s'eteint ; forte, elle garde une
    /// vingtaine de volts.
    pub fn vieillir(&mut self, v: f64, dt: f64) {
        if self.g <= MORT {
            if v.abs() > self.amorce {
                self.g = NAIT;
            }
            return;
        }
        let i = (v * self.g).abs();
        let voulu = i * i / (3e4 * self.epais + i * (20.0 + 5e3 * self.epais));
        self.g = (voulu + (self.g - voulu) * (-dt / if voulu > self.g { OUVRE } else { ETEINT }).exp()).max(MORT);
        if self.g < 1e-6 {
            self.g = MORT;
        }
    }
    pub fn vif(&self) -> bool {
        self.g > MORT
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Genre {
    Jonction(Jonction),
    Bipolaire(Bipolaire),
    Champ(Champ),
    Lampe(Lampe),
    Eclateur(Eclateur),
}

impl Genre {
    pub fn bornes(&self) -> usize {
        match self {
            Genre::Jonction(_) | Genre::Eclateur(_) => 2,
            Genre::Bipolaire(_) => 3,
            Genre::Champ(_) => 4,
            Genre::Lampe(l) => 2 + l.influence.len(),
        }
    }
    /// Le courant qui entre par chaque borne (A) et sa pente avec la tension de chacune (S, en lignes).
    pub fn courants(&self, v: &[f64], t: f64, i: &mut [f64], j: &mut [f64]) {
        match self {
            Genre::Jonction(x) => {
                let (c, g) = x.courant(v[0] - v[1], t);
                (i[0], i[1]) = (c, -c);
                j[..4].copy_from_slice(&[g, -g, -g, g]);
            }
            Genre::Bipolaire(x) => x.courants(v, t, i, j),
            Genre::Champ(x) => x.courants(v, t, i, j),
            Genre::Lampe(x) => x.courants(v, t, i, j),
            Genre::Eclateur(x) => {
                let c = x.g * (v[0] - v[1]);
                (i[0], i[1]) = (c, -c);
                j[..4].copy_from_slice(&[x.g, -x.g, -x.g, x.g]);
            }
        }
    }
    /// Les charges entre ses bornes, sous ces tensions : (borne, borne, coulombs, farads). Toujours autant, dans le meme ordre.
    pub fn charges(&self, v: &[f64], t: f64, mut dit: impl FnMut(usize, usize, f64, f64)) {
        let mut droite = |a: usize, b: usize, c: f64| dit(a, b, c * (v[a] - v[b]), c);
        match self {
            Genre::Jonction(x) => {
                let (q, c) = x.charge(v[0] - v[1], t);
                dit(0, 1, q, c);
            }
            Genre::Bipolaire(x) => {
                for b in [0, 2] {
                    let (q, c) = x.charge(x.sens * (v[1] - v[b]), t);
                    dit(1, b, x.sens * q, c);
                }
            }
            Genre::Champ(x) => {
                let c = 0.5 * x.cox * x.aire;
                droite(1, 0, c);
                droite(1, 2, c);
            }
            Genre::Lampe(x) => x.capas.iter().enumerate().for_each(|(a, c)| droite(0, 2 + a, *c)),
            Genre::Eclateur(x) => droite(0, 1, EPS0 * x.aire / x.epais),
        }
    }
    /// Ramene un essai trop hardi (`neuf`) pres du precedent, la ou une exponentielle s'emballe. `retient` : (essai, precedent,
    /// echelle, seuil) -> essai. Rend vrai s'il a fallu.
    pub fn retenir(&self, vieux: &[f64], neuf: &mut [f64], t: f64, retient: impl Fn(f64, f64, f64, f64) -> f64) -> bool {
        let vt = KB_E * t;
        let seuil = |is: f64| (vt * (0.7 * vt / is.max(1e-40)).ln()).max(0.02);
        match self {
            Genre::Jonction(x) => {
                let (v, w) = (vieux[0] - vieux[1], neuf[0] - neuf[1]);
                let u = if w < -0.5 * x.claque {
                    let l = x.raideur();
                    -retient(-w - x.claque, -v - x.claque, l, l * (0.7e3 * l).ln().max(1.0)) - x.claque
                } else {
                    retient(w, v, vt, seuil(x.is * x.chaud(t)))
                };
                neuf[0] = neuf[1] + u;
                (u - w).abs() > 1e-9
            }
            Genre::Bipolaire(x) => {
                let mut tenu = false;
                let s = seuil(x.saturations(t).0);
                for b in [0, 2] {
                    let (v, w) = (x.sens * (vieux[1] - vieux[b]), x.sens * (neuf[1] - neuf[b]));
                    let u = retient(w, v, vt, s);
                    neuf[b] = neuf[1] - x.sens * u;
                    tenu |= (u - w).abs() > 1e-9;
                }
                tenu
            }
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::matieres::{matiere, rang};

    fn semi(mot: &str) -> Semi {
        matiere(rang(mot).unwrap()).semi.unwrap()
    }

    /// Les pentes que chaque composant annonce sont bien celles de ses courants, et ce qui entre ressort.
    #[test]
    fn les_pentes_sont_les_vraies() {
        let base = semi("silicium_p_leger");
        let bip = |sens| Genre::Bipolaire(Bipolaire { sens, aire: 1e-4, large: 2e-5, base: if sens > 0.0 { base } else { semi("silicium_n_leger") }, bouts: [5e24; 2] });
        let champ = |sens| Genre::Champ(Champ { sens, corps: if sens > 0.0 { base } else { semi("silicium_n_leger") }, cox: 3.45e-4, sortie: 4.08, aire: 1e-3, forme: 4.0 });
        let lampe = Genre::Lampe(Lampe { aire: 5e-5, sortie: 4.55, perveance: 2e-5, influence: vec![0.9, 0.06], arrete: vec![0.1, 1.0], capas: vec![1e-12; 2] });
        let l: Vec<(Genre, f64, Vec<Vec<f64>>)> = vec![
            (Genre::Jonction(Jonction::pn(&base, &semi("silicium_n"), 1e-4, [0.0; 2])), 300.0, vec![vec![0.55, 0.0], vec![-5.0, 0.0], vec![-61.0, 200.0], vec![0.0, 0.1]]),
            (Genre::Jonction(Jonction::schottky(&semi("galene"), 1e-8)), 300.0, vec![vec![0.2, 0.0], vec![-0.3, 0.0]]),
            (bip(1.0), 300.0, vec![vec![5.0, 0.45, 0.0], vec![0.05, 0.5, 0.0], vec![0.0, 0.45, 3.0], vec![12.0, 0.62, 0.0]]),
            (bip(-1.0), 320.0, vec![vec![-5.0, -0.45, 0.0], vec![-0.1, -0.45, 0.0]]),
            (champ(1.0), 300.0, vec![vec![5.0, 3.0, 0.0, 0.0], vec![0.3, 4.0, 0.0, 0.0], vec![2.0, 0.1, 0.0, -1.0], vec![0.0, 4.0, 2.0, 0.0]]),
            (champ(-1.0), 300.0, vec![vec![0.0, 0.0, 5.0, 5.0], vec![4.8, 1.0, 5.0, 5.0]]),
            (lampe, 2400.0, vec![vec![0.0, 6.0, -1.0, 100.0], vec![0.0, 6.0, 5.0, 100.0], vec![0.0, 2.0, 0.5, -20.0], vec![0.0, 6.0, -9.0, 60.0]]),
        ];
        for (g, t, points) in l {
            let n = g.bornes();
            for v in points {
                let (mut i, mut j) = (vec![0.0; n], vec![0.0; n * n]);
                g.courants(&v, t, &mut i, &mut j);
                let fort = i.iter().fold(1e-12f64, |m, x| m.max(x.abs()));
                assert!(i.iter().sum::<f64>().abs() < 1e-9 * fort, "{g:?} {v:?} : {i:?}");
                for b in 0..n {
                    let (mut a, mut c, mut poubelle) = (vec![0.0; n], vec![0.0; n], vec![0.0; n * n]);
                    let h = 1e-6;
                    let (mut x, mut y) = (v.clone(), v.clone());
                    x[b] += h;
                    y[b] -= h;
                    g.courants(&x, t, &mut a, &mut poubelle);
                    g.courants(&y, t, &mut c, &mut poubelle);
                    for k in 0..n {
                        let vraie = (a[k] - c[k]) / (2.0 * h);
                        assert!((vraie - j[k * n + b]).abs() < 2e-3 * (vraie.abs() + 1e-2 * fort), "{g:?} {v:?} d{k}/d{b} : {vraie} et non {}", j[k * n + b]);
                    }
                }
            }
        }
    }

    /// Des ordres de grandeur que donnent les livres.
    #[test]
    fn les_jonctions_ont_leurs_vraies_tensions() {
        let v = |j: &Jonction, i: f64| {
            let (mut a, mut b) = (0.0, 3.0);
            for _ in 0..60 {
                let m = 0.5 * (a + b);
                if j.courant(m, 300.0).0 > i { b = m } else { a = m }
            }
            a
        };
        // Un millimetre carre de silicium : 0,6 a 0,8 V a dix milliamperes ; de germanium, 0,1 a 0,3 V.
        let si = Jonction::pn(&semi("silicium_p"), &semi("silicium_n_leger"), 1e-6, [0.0; 2]);
        let ge = Jonction::pn(&semi("germanium_p"), &semi("germanium_n"), 1e-6, [0.0; 2]);
        let pbs = Jonction::schottky(&semi("galene"), 8e-9);
        println!("a dix milliamperes : silicium {:.3} V, germanium {:.3} V ; la galene a 0,1 mA : {:.3} V", v(&si, 0.01), v(&ge, 0.01), v(&pbs, 1e-4));
        assert!((0.6..0.8).contains(&v(&si, 0.01)) && (0.1..0.3).contains(&v(&ge, 0.01)) && (0.05..0.3).contains(&v(&pbs, 1e-4)));
        // Le claquage : 1e21 et 1e23 atomes par metre cube tiennent trois cents et dix volts ; tres dopees, quatre a cinq.
        println!("claquages : {:.0} V, {:.1} V, {:.1} V", si.claque, claquage(&semi("silicium_p_moyen"), &semi("silicium_n")), claquage(&semi("silicium_p"), &semi("silicium_n")));
        assert!((250.0..400.0).contains(&si.claque) && (9.0..13.0).contains(&claquage(&semi("silicium_p_moyen"), &semi("silicium_n"))) && (3.5..6.0).contains(&claquage(&semi("silicium_p"), &semi("silicium_n"))));
        // Un canal sur du silicium P leger : un volt environ sous cent nanometres d'oxyde.
        let c = Champ { sens: 1.0, corps: semi("silicium_p_leger"), cox: 3.9 * EPS0 / 1e-7, sortie: 4.08, aire: 1.0, forme: 1.0 };
        println!("seuil sous aluminium : {:.2} V ; sous cuivre : {:.2} V", c.seuil(300.0).0, Champ { sortie: 4.65, ..c }.seuil(300.0).0);
        assert!((0.0..0.5).contains(&c.seuil(300.0).0));
    }
}
