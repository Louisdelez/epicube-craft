//! Le plan d'une piece : seize cases de cote, chacune d'une vraie matiere (ou d'air). Un bloc fait un metre, une case
//! 6,25 cm. Une case peut aussi ne tenir qu'un fil, une tole, un bobinage ou un aimant oriente.
use crate::taille;
use crate::informatique::paquet;
use crate::matieres::{matiere, Matiere, MATIERES};

pub const N: usize = 16;
pub const CASES: usize = N * N * N;
/// Le cote d'une case ordinaire (m), et le meme en nanometres.
pub const H: f64 = 1.0 / N as f64;
pub const PAS: u32 = 62_500_000;
/// Les cases les plus fines et les plus grosses qu'un plan puisse avoir (nm). Plus grand qu'un seizieme de metre, on assemble des blocs.
pub const PAS_PERMIS: (u32, u32) = (10, PAS);

thread_local! {
    /// L'echelle du moment : le cote d'une case (m), et celui d'une piece de seize cases.
    static ECHELLE: std::cell::Cell<(f64, f64)> = const { std::cell::Cell::new((H, 1.0)) };
}
/// Le cote d'une case (m), a l'echelle du moment. Tout le noyau compte avec lui.
#[inline]
pub fn cube() -> f64 {
    ECHELLE.with(|e| e.get().0)
}
/// Le cote d'une piece (m) : un bloc du monde, ou bien moins.
#[inline]
pub fn pave() -> f64 {
    ECHELLE.with(|e| e.get().1)
}
/// Ce qu'une masse, un volume ou une chaleur devient a cette echelle ; un aussi pour les pieces d'un metre. Les seuils sous lesquels on
/// ne compte plus rien en dependent : un milligramme est beaucoup dans une montre.
#[inline]
pub fn pave3() -> f64 {
    let c = pave();
    c * c * c
}
/// Le cote d'une case de tant de nanometres (m).
pub fn metres(pas: u32) -> f64 {
    if pas == PAS { H } else { pas as f64 * 1e-9 }
}
/// Tant que cette garde vit, ce fil de calcul compte a cette echelle.
pub struct Echelle((f64, f64));
impl Echelle {
    pub fn de(pas: u32) -> Echelle {
        let h = metres(pas);
        Echelle(ECHELLE.with(|e| e.replace((h, if pas == PAS { 1.0 } else { h * N as f64 }))))
    }
}
impl Drop for Echelle {
    fn drop(&mut self) {
        ECHELLE.with(|e| e.set(self.0));
    }
}
/// Combien de corps differents une piece peut avoir.
pub const CORPS_MAX: usize = 120;
pub const NOM_MAX: usize = 40;
/// La part de cuivre dans un bobinage serre (le reste : le vernis et les jours).
pub const REMPLI: f64 = 0.6;
/// L'epaisseur d'une plaquette de silicium, et d'une carte (m).
pub const PLAQUETTE: f64 = 5e-4;
pub const CARTE: f64 = 1.6e-3;
/// Le plus long circuit, et le plus long programme (octets).
pub const CIRCUIT_MAX: usize = 24_000;
pub const PROGRAMME_MAX: usize = 48_000;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Forme {
    Massif,
    /// Un fil au milieu de la case.
    Fil,
    /// Une tole ou une toile, de cette epaisseur.
    Feuille,
    /// Un fil vernis enroule autour de l'axe `axe`.
    Bobine,
    /// Un aimant dont le nord regarde la face `axe` (l'ordre de `geometrie::FACES`).
    Aimant,
    /// Une partie qui coulisse le long de `axe` dans ce qui l'entoure : un piston, une tige, un clapet. Sa mesure : le jeu
    /// qui la separe des parois.
    Coulisse,
    /// Un bloc perce d'un trou rond de ce diametre, le long de `axe`.
    Perce,
    /// Une couche deposee a chaud ou sous vide : comme une feuille, mais sa mesure est en nanometres.
    Film,
    /// Une plaquette de silicium, ou une plaque de verre, ou l'on a grave le circuit du plan. Sa mesure : la largeur du trait, en
    /// nanometres.
    Grave,
    /// Une carte : une plaque isolante, et dessus des pistes de cuivre trop fines pour etre dessinees. Elle mene a la puce qui la
    /// touche tous les conducteurs qu'elle touche. Sa mesure : l'epaisseur du cuivre.
    Imprime,
}

pub const FORMES: [(Forme, &str); 10] = [(Forme::Massif, "Massif"), (Forme::Fil, "Fil"), (Forme::Feuille, "Feuille"), (Forme::Bobine, "Bobine"), (Forme::Aimant, "Aimant"), (Forme::Coulisse, "Glisse"), (Forme::Perce, "Percé"), (Forme::Film, "Film"), (Forme::Grave, "Gravé"), (Forme::Imprime, "Imprimé")];

/// De quoi est faite une case : sa matiere, sa forme, l'epaisseur ou le diametre en micrometres, et son sens.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub struct Corps {
    pub matiere: u8,
    pub forme: Forme,
    pub mesure: u16,
    pub axe: u8,
    /// Sa taille (dalle, pente, rondin... : `taille::TAILLES`), et le sens ou elle est posee. (0, 0) : un cube.
    pub taille: (u8, u8),
}

impl Corps {
    pub fn massif(matiere: u8) -> Corps {
        Corps { matiere, forme: Forme::Massif, mesure: 0, axe: 0, taille: (0, 0) }
    }
    /// Le meme corps, taille ainsi ; ce qui ne se taille pas (un fil, une feuille) reste tel quel.
    pub fn en(self, t: (u8, u8)) -> Corps {
        Corps { taille: if self.se_taille() { taille::vraie(t) } else { (0, 0) }, ..self }
    }
    pub fn se_taille(&self) -> bool {
        matches!(self.forme, Forme::Massif | Forme::Aimant | Forme::Coulisse) && self.m().nature != crate::matieres::Nature::Vide && self.m().mot != "eau"
    }
    pub fn entier(&self) -> bool {
        self.taille.0 == taille::CUBE
    }
    /// Un cube plein d'une sorte bien a lui de cette matiere : ce bois-ci, cette pierre-la. Le noyau n'en sait que le numero (celui de
    /// l'objet du jeu d'ou il vient, sur vingt-quatre bits) ; il se range dans la mesure et l'axe, dont un massif ne se sert pas.
    pub fn nuance(matiere: u8, n: u32) -> Corps {
        debug_assert!(n < 1 << 24);
        Corps { matiere, forme: Forme::Massif, mesure: n as u16, axe: (n >> 16) as u8, taille: (0, 0) }
    }
    /// Sa nuance ; 0 : la matiere, quelle qu'en soit la sorte.
    pub fn sorte(&self) -> u32 {
        if self.forme == Forme::Massif { (self.axe as u32) << 16 | self.mesure as u32 } else { 0 }
    }
    /// Peut-il s'ecrire dans un plan ?
    pub fn permis(&self) -> bool {
        self.matiere != 0 && (self.matiere as usize) < MATIERES.len() && (self.axe < 6 || self.forme == Forme::Massif)
            && (self.taille == (0, 0) || (self.taille.0 as usize) < taille::TAILLES.len() && self.taille.0 != 0 && self.se_taille() && taille::vraie(self.taille) == self.taille)
    }
    pub fn m(&self) -> &'static Matiere {
        matiere(self.matiere)
    }
    /// Son epaisseur ou son diametre (m).
    pub fn d(&self) -> f64 {
        match self.forme {
            Forme::Grave => PLAQUETTE,
            Forme::Imprime => CARTE,
            Forme::Film => self.mesure.max(1) as f64 * 1e-9,
            _ => (self.mesure.max(1) as f64 * 1e-6).min(cube()),
        }
    }
    /// Une couche mince, qui touche des deux cotes ce qui la borde.
    pub fn mince(&self) -> bool {
        matches!(self.forme, Forme::Feuille | Forme::Film)
    }
    /// Une etoffe : l'air la gonfle, et sans lui elle retombe.
    pub fn toile(&self) -> bool {
        self.forme == Forme::Feuille && self.m().souple()
    }
    /// Plus mince que sa case dans un seul sens.
    pub fn plate(&self) -> bool {
        self.mince() || matches!(self.forme, Forme::Grave | Forme::Imprime)
    }
    /// L'aire qu'elle offre de face (m2) : une couche mince s'y montre en entier, un fil seulement son bout.
    pub fn de_face(&self) -> f64 {
        cube() * cube() * if self.plate() { 1.0 } else { self.section() }
    }
    /// La part de la case que la matiere traverse, vue d'une face.
    pub fn section(&self) -> f64 {
        match self.forme {
            Forme::Massif | Forme::Aimant | Forme::Coulisse if !self.entier() => taille::TAILLES[self.taille.0 as usize].volume,
            Forme::Massif | Forme::Aimant | Forme::Coulisse => 1.0,
            Forme::Perce => 1.0 - (std::f64::consts::FRAC_PI_4 * self.d() * self.d() / (cube() * cube())).min(0.8),
            Forme::Fil => (std::f64::consts::FRAC_PI_4 * self.d() * self.d() / (cube() * cube())).min(1.0),
            Forme::Feuille | Forme::Film | Forme::Grave | Forme::Imprime => (self.d() / cube()).min(1.0),
            Forme::Bobine => REMPLI,
        }
    }
    /// La part de la case que la matiere remplit.
    pub fn volume(&self) -> f64 {
        self.section()
    }
    /// L'aire que la case montre a l'air, pour `faces` faces libres sur six.
    pub fn aire(&self, faces: usize) -> f64 {
        match self.forme {
            Forme::Fil => std::f64::consts::PI * self.d() * cube() * if faces == 0 { 0.0 } else { 1.0 },
            Forme::Feuille | Forme::Film | Forme::Grave | Forme::Imprime => 2.0 * cube() * cube() * if faces == 0 { 0.0 } else { 1.0 },
            _ => faces as f64 * cube() * cube(),
        }
    }
    /// Les spires par metre carre de bobinage.
    pub fn spires(&self) -> f64 {
        REMPLI / (std::f64::consts::FRAC_PI_4 * self.d() * self.d())
    }
}

/// Comment une face tient a la piece d'a cote.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Liaison {
    #[default]
    Soudee,
    /// Elle tourne autour de l'axe de cette face, dans un palier.
    Pivot,
    /// Elle touche sans tenir (un balai).
    Libre,
}

pub const LIAISONS: [(Liaison, &str); 3] = [(Liaison::Soudee, "Fixe"), (Liaison::Pivot, "Pivot"), (Liaison::Libre, "Libre")];

/// Ce qui se grave dans les plaquettes d'un plan : le texte de son circuit (`informatique::masque`), et celui du programme que retiennent
/// ses memoires mortes.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Gravure {
    pub circuit: String,
    pub programme: String,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Plan {
    pub nom: String,
    pub corps: Vec<Corps>,
    /// 0 : l'air ; sinon le rang du corps, plus un.
    pub cases: Vec<u8>,
    pub liaisons: [Liaison; 6],
    pub gravure: Option<Gravure>,
    /// Le cote d'une de ses cases (nm).
    pub pas: u32,
}

impl Default for Plan {
    fn default() -> Plan {
        Plan { nom: String::new(), corps: Vec::new(), cases: vec![0; CASES], liaisons: [Liaison::Soudee; 6], gravure: None, pas: PAS }
    }
}

#[inline]
pub fn rang(p: [usize; 3]) -> usize {
    p[0] + N * p[2] + N * N * p[1]
}
#[inline]
pub fn place(i: usize) -> [usize; 3] {
    [i % N, i / (N * N), i / N % N]
}
/// Le milieu de cette case, depuis le milieu de la piece (m).
#[inline]
pub fn milieu(i: usize) -> [f64; 3] {
    let (h, c) = ECHELLE.with(|e| e.get());
    place(i).map(|k| (k as f64 + 0.5) * h - 0.5 * c)
}
/// La case d'a cote, s'il y en a une dans la piece.
#[inline]
pub fn voisine(i: usize, f: usize) -> Option<usize> {
    let mut p = place(i);
    let a = f / 2;
    if f % 2 == 0 {
        p[a] += 1;
        (p[a] < N).then(|| rang(p))
    } else {
        (p[a] > 0).then(|| {
            p[a] -= 1;
            rang(p)
        })
    }
}

impl Plan {
    pub fn nouveau(nom: &str) -> Plan {
        Plan { nom: nom.into(), ..Default::default() }
    }
    /// Compter a l'echelle de ce plan, tant que la garde vit.
    pub fn echelle(&self) -> Echelle {
        Echelle::de(self.pas)
    }
    /// Le meme dessin a une autre echelle : ses fils et ses toles maigrissent avec lui.
    pub fn reduit(&self, pas: u32) -> Plan {
        let k = pas as f64 / self.pas as f64;
        let mut p = Plan { pas, ..self.clone() };
        for c in &mut p.corps {
            if !matches!(c.forme, Forme::Massif | Forme::Aimant | Forme::Grave) {
                c.mesure = (c.mesure as f64 * k).round().clamp(1.0, 65_535.0) as u16;
            }
        }
        p
    }
    pub fn corps_de(&self, i: usize) -> Option<&Corps> {
        self.cases[i].checked_sub(1).and_then(|k| self.corps.get(k as usize))
    }
    /// Le numero d'un corps, ajoute s'il est nouveau ; None : il y en a deja trop.
    pub fn numero(&mut self, c: Corps) -> Option<u8> {
        if let Some(k) = self.corps.iter().position(|x| *x == c) {
            return Some(k as u8 + 1);
        }
        (self.corps.len() < CORPS_MAX).then(|| {
            self.corps.push(c);
            self.corps.len() as u8
        })
    }
    /// Pose un corps dans toutes les cases que choisit `ou`.
    pub fn remplir(&mut self, c: Corps, ou: impl Fn([usize; 3]) -> bool) -> &mut Plan {
        if let Some(k) = self.numero(c) {
            for i in 0..CASES {
                if ou(place(i)) {
                    self.cases[i] = k;
                }
            }
        }
        self
    }
    pub fn vider(&mut self, ou: impl Fn([usize; 3]) -> bool) -> &mut Plan {
        for i in 0..CASES {
            if ou(place(i)) {
                self.cases[i] = 0;
            }
        }
        self
    }
    pub fn vide(&self) -> bool {
        self.cases.iter().all(|c| *c == 0)
    }
    /// Retire les corps dont plus aucune case n'est faite.
    pub fn ranger(&mut self) {
        let mut neuf = vec![0u8; self.corps.len() + 1];
        let mut gardes = Vec::new();
        for c in &mut self.cases {
            let k = *c as usize;
            if k == 0 {
                continue;
            }
            if neuf[k] == 0 {
                gardes.push(self.corps[k - 1]);
                neuf[k] = gardes.len() as u8;
            }
            *c = neuf[k];
        }
        self.corps = gardes;
    }

    pub fn ecrire(&self) -> Vec<u8> {
        // Une piece ordinaire s'ecrit comme avant qu'il y ait des echelles : sa cle n'a pas change.
        let fine = self.pas != PAS;
        let taille = self.corps.iter().any(|c| !c.entier());
        let mut v = vec![1 + self.gravure.is_some() as u8 + 2 * fine as u8 + 4 * taille as u8];
        if fine {
            v.extend(self.pas.to_le_bytes());
        }
        let nom: String = self.nom.chars().take(NOM_MAX).collect();
        v.push(nom.len() as u8);
        v.extend(nom.as_bytes());
        v.extend(self.liaisons.map(|l| LIAISONS.iter().position(|x| x.0 == l).unwrap() as u8));
        v.push(self.corps.len() as u8);
        for c in &self.corps {
            v.push(c.matiere);
            v.push(FORMES.iter().position(|x| x.0 == c.forme).unwrap() as u8);
            v.extend(c.mesure.to_le_bytes());
            v.push(c.axe);
            if taille {
                v.extend([c.taille.0, c.taille.1]);
            }
        }
        let mut i = 0;
        while i < CASES {
            let n = self.cases[i..].iter().take(255).take_while(|c| **c == self.cases[i]).count();
            v.extend([n as u8, self.cases[i]]);
            i += n;
        }
        if let Some(g) = &self.gravure {
            for t in [&g.circuit, &g.programme] {
                let s = paquet::serrer(t.as_bytes());
                v.extend((t.len() as u16).to_le_bytes());
                v.extend((s.len() as u16).to_le_bytes());
                v.extend(s);
            }
        }
        v
    }

    /// Relit un plan ; None s'il est abime. Un plan vient aussi des joueurs : tout y est verifie.
    pub fn lire(o: &[u8]) -> Option<Plan> {
        let mut it = o.iter().copied();
        let genre = it.next()?.checked_sub(1).filter(|g| *g < 8)?;
        let grave = genre & 1 == 1;
        let pas = if genre & 2 == 2 {
            let p = u32::from_le_bytes([it.next()?, it.next()?, it.next()?, it.next()?]);
            (p >= PAS_PERMIS.0 && p < PAS).then_some(p)?
        } else {
            PAS
        };
        let n = it.next()? as usize;
        let nom = String::from_utf8((0..n).map(|_| it.next()).collect::<Option<Vec<u8>>>()?).ok()?;
        if nom.chars().count() > NOM_MAX || nom.chars().any(|c| c.is_control()) {
            return None;
        }
        let mut liaisons = [Liaison::Soudee; 6];
        for l in &mut liaisons {
            *l = LIAISONS.get(it.next()? as usize)?.0;
        }
        let n = it.next()? as usize;
        if n > CORPS_MAX {
            return None;
        }
        let mut corps = Vec::new();
        for _ in 0..n {
            let matiere = it.next()?;
            let forme = FORMES.get(it.next()? as usize)?.0;
            let mesure = u16::from_le_bytes([it.next()?, it.next()?]);
            let axe = it.next()?;
            let taille = if genre & 4 == 4 { (it.next()?, it.next()?) } else { (0, 0) };
            corps.push(Some(Corps { matiere, forme, mesure, axe, taille }).filter(Corps::permis)?);
        }
        let mut cases = Vec::with_capacity(CASES);
        while cases.len() < CASES {
            let (n, c) = (it.next()? as usize, it.next()?);
            if n == 0 || c as usize > corps.len() || cases.len() + n > CASES {
                return None;
            }
            cases.resize(cases.len() + n, c);
        }
        let mut texte = |max: usize| -> Option<String> {
            let [n, l] = [0; 2].map(|_: usize| it.next().zip(it.next()).map(|(a, b)| u16::from_le_bytes([a, b]) as usize));
            let s: Vec<u8> = (0..l?).map(|_| it.next()).collect::<Option<_>>()?;
            let t = String::from_utf8(paquet::deplier(&s, n.filter(|n| *n <= max)?)?).ok()?;
            t.chars().all(|c| c == '\n' || !c.is_control()).then_some(t)
        };
        let gravure = if grave { Some(Gravure { circuit: texte(CIRCUIT_MAX)?, programme: texte(PROGRAMME_MAX)? }) } else { None };
        it.next().is_none().then_some(Plan { nom, corps, cases, liaisons, gravure, pas })
    }

    /// La cle du plan : deux plans pareils ont la meme. Jamais nulle.
    pub fn cle(&self) -> u64 {
        cle_de(&self.ecrire())
    }
}

pub fn cle_de(o: &[u8]) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    for b in o {
        h = (h ^ *b as u64).wrapping_mul(0x100_0000_01b3);
    }
    // Un dernier brassage : les bits du haut dependent de tous.
    h ^= h >> 32;
    h = h.wrapping_mul(0xd6e8_feb8_6659_fd93);
    h ^= h >> 32;
    h.max(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn un_plan_se_relit_et_un_plan_abime_se_refuse() {
        for p in crate::exemples::tous() {
            let o = p.ecrire();
            let q = Plan::lire(&o).expect("il se relit");
            assert_eq!((q.cle(), &q), (p.cle(), &p));
            assert!(o.len() < if p.gravure.is_some() { 24_000 } else { 9_000 }, "{} : {} octets", p.nom, o.len());
            assert!(Plan::lire(&o[..o.len() - 1]).is_none());
            let mut x = o.clone();
            x.push(0);
            assert!(Plan::lire(&x).is_none());
            // N'importe quel octet change : jamais de panique.
            for k in 0..o.len().min(300) {
                let mut x = o.clone();
                x[k] = x[k].wrapping_add(97);
                let _ = Plan::lire(&x);
            }
        }
    }

    #[test]
    fn les_cases_et_leurs_voisines() {
        for i in [0, 17, 4095, 1234] {
            assert_eq!(rang(place(i)), i);
            for f in 0..6 {
                if let Some(j) = voisine(i, f) {
                    assert_eq!(voisine(j, f ^ 1), Some(i));
                }
            }
        }
    }
}
