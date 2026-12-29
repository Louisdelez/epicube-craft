//! Une puce, telle que le masque la decrit : des fils de un a soixante-quatre bits, les operations qui les relient, ses registres,
//! ses memoires et ses broches. Chaque operation se fond en vraies portes (`portes`) : c'est d'elles que viennent les transistors, l'aire
//! et le temps qu'elle prend. Le calcul, lui, se fait mot par mot : un essai verifie que les portes donnent la meme chose.

pub type Net = u32;
/// Pas de fil la.
pub const RIEN: Net = u32::MAX;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Quoi {
    Non,
    Et,
    Ou,
    Oux,
    /// a + b + c (c : une retenue d'un bit, ou rien).
    Plus,
    Moins,
    Egal,
    /// a < b, sans signe, puis avec.
    Petit,
    PetitS,
    /// c ? a : b
    Choix,
    /// Les bits de `a` a partir de `k`.
    Tranche,
    /// `a` au-dessus de `b`, qui a `k` bits.
    Colle,
    /// Le bit `a`, autant de fois que la largeur du resultat.
    Repete,
    /// Un bit au moins ; tous les bits ; un nombre impair de bits.
    Un,
    Tous,
    Impair,
    /// a << b, a >> b
    Gauche,
    Droite,
    /// La table `k` : la voie que designe `a`, sinon `b`.
    Selon,
    /// Le mot `a` de la memoire `k`.
    Lit,
    /// Des fils du dehors ou plusieurs parlent tour a tour, et une ligne que l'on regarde : le moteur seul en fait.
    Bus,
    Sonde,
    /// Une table de petits nombres : le moteur y range tout un nuage de portes.
    Table,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Op {
    pub q: Quoi,
    pub s: Net,
    pub a: Net,
    pub b: Net,
    pub c: Net,
    pub k: u32,
}

#[derive(Clone, Debug)]
pub struct Registre {
    pub nom: String,
    pub q: Net,
    pub d: Net,
    /// Il ne prend sa nouvelle valeur que si ce bit est a un.
    pub si: Net,
    pub horloge: Net,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Genre {
    /// Six transistors par bit, tout s'oublie sans courant.
    Vive,
    /// Un transistor par bit, la ou le masque en met un.
    Morte,
    /// Une grille flottante par bit : elle garde ses electrons des annees, mais s'ecrit lentement.
    Durable,
    /// Chaque bit allume un point ; tant de mots par ligne.
    Ecran { par: u32 },
}

#[derive(Clone, Debug)]
pub struct Memoire {
    pub nom: String,
    pub genre: Genre,
    pub mots: u32,
    pub largeur: u8,
    pub horloge: Net,
    /// Adresse, valeur, et le bit qui permet d'ecrire.
    pub ecrit: Vec<[Net; 3]>,
    /// Combien d'endroits la lisent en meme temps.
    pub lectures: u32,
    pub contenu: Vec<u64>,
}

#[derive(Clone, Debug)]
pub struct Port {
    pub nom: String,
    pub largeur: u8,
    /// Le numero de chacune de ses broches, le bit de poids faible d'abord. Elles se comptent a partir de un.
    pub broches: Vec<u16>,
    /// Ce que la puce y lit.
    pub entree: Net,
    /// Ce qu'elle y pousse : la valeur, et le bit qui ouvre le passage (ou rien : toujours).
    pub sorties: Vec<(Net, Net)>,
    /// La resistance de ses transistors de sortie, si le masque la demande (ohms).
    pub ohms: Option<f64>,
}

#[derive(Clone, Debug)]
pub struct Touches {
    pub nom: String,
    pub net: Net,
    /// Ce qui est ecrit sur chacune, et combien par rang.
    pub noms: Vec<String>,
    pub par: u32,
}

#[derive(Clone, Debug, Default)]
pub struct Puce {
    pub nom: String,
    pub largeurs: Vec<u8>,
    pub fixes: Vec<(Net, u64)>,
    pub ops: Vec<Op>,
    pub tables: Vec<Vec<Net>>,
    pub registres: Vec<Registre>,
    pub memoires: Vec<Memoire>,
    pub ports: Vec<Port>,
    pub touches: Vec<Touches>,
    /// Ce qui bat tout seul : le fil, et ses battements par seconde.
    pub oscillateurs: Vec<(Net, f64)>,
    /// A un tant que l'alimentation vient d'arriver.
    pub eveils: Vec<Net>,
    pub plus: Vec<u16>,
    pub moins: Vec<u16>,
    /// Les fils que le masque a nommes, pour les instruments.
    pub noms: Vec<(String, Net)>,
}

pub fn masque_de(l: u8) -> u64 {
    if l >= 64 { u64::MAX } else { (1 << l) - 1 }
}

/// Ce que vaut une operation, d'apres ce que valent ses entrees. `la` et `ls` : la largeur de `a` et celle du resultat. Une table et une
/// memoire se lisent ailleurs.
#[inline(always)]
pub fn faire(q: Quoi, a: u64, b: u64, c: u64, k: u32, la: u8, ls: u8) -> u64 {
    let m = masque_de(ls);
    match q {
        Quoi::Non => !a & m,
        Quoi::Et => a & b,
        Quoi::Ou => a | b,
        Quoi::Oux => a ^ b,
        Quoi::Plus => a.wrapping_add(b).wrapping_add(c) & m,
        Quoi::Moins => a.wrapping_sub(b) & m,
        Quoi::Egal => (a == b) as u64,
        Quoi::Petit => (a < b) as u64,
        Quoi::PetitS => {
            let signe = 1u64 << (la - 1);
            ((a ^ signe) < (b ^ signe)) as u64
        }
        Quoi::Choix => if c & 1 != 0 { a } else { b },
        Quoi::Tranche => a >> k & m,
        Quoi::Colle => a << k | b,
        Quoi::Repete => (a & 1).wrapping_neg() & m,
        Quoi::Un => (a != 0) as u64,
        Quoi::Tous => (a == masque_de(la)) as u64,
        Quoi::Impair => a.count_ones() as u64 & 1,
        Quoi::Gauche => if b > 63 { 0 } else { a << b & m },
        Quoi::Droite => if b > 63 { 0 } else { a >> b },
        Quoi::Selon | Quoi::Lit | Quoi::Bus | Quoi::Sonde | Quoi::Table => b,
    }
}

impl Puce {
    pub fn largeur(&self, n: Net) -> u8 {
        self.largeurs.get(n as usize).copied().unwrap_or(1)
    }
    /// Les fils que lit une operation.
    pub fn lus(&self, o: &Op) -> Vec<Net> {
        let mut l: Vec<Net> = [o.a, o.b, o.c].into_iter().filter(|n| *n != RIEN).collect();
        if o.q == Quoi::Selon {
            l.extend(self.tables[o.k as usize].iter().filter(|n| **n != RIEN));
        }
        l
    }
    /// Combien de broches il lui faut.
    pub fn broches(&self) -> u16 {
        self.ports.iter().flat_map(|p| &p.broches).chain(&self.plus).chain(&self.moins).copied().max().unwrap_or(0)
    }
    /// Le nom d'une broche : `adr3`, `plus`.
    pub fn nom_de(&self, broche: u16) -> Option<String> {
        if self.plus.contains(&broche) {
            return Some("plus".into());
        }
        if self.moins.contains(&broche) {
            return Some("moins".into());
        }
        self.ports.iter().find_map(|p| p.broches.iter().position(|b| *b == broche).map(|k| if p.largeur == 1 { p.nom.clone() } else { format!("{}{k}", p.nom) }))
    }
    /// L'ecran, s'il y en a un : la memoire, ses points en large et en haut.
    pub fn ecran(&self) -> Option<(usize, u32, u32)> {
        self.memoires.iter().enumerate().find_map(|(k, m)| match m.genre {
            Genre::Ecran { par } => Some((k, par * m.largeur as u32, m.mots.div_ceil(par))),
            _ => None,
        })
    }
    /// Combien d'octets prend un mot de l'ecran.
    fn octets(&self) -> usize {
        self.ecran().map_or(1, |e| (self.memoires[e.0].largeur as usize).div_ceil(8))
    }
    /// Les mots de l'ecran, serres : ce qui voyage jusqu'a ceux qui le regardent.
    pub fn serrer_ecran(&self, mots: &[u64]) -> Vec<u8> {
        let n = self.octets();
        super::paquet::serrer(&mots.iter().flat_map(|m| m.to_be_bytes()[8 - n..].to_vec()).collect::<Vec<u8>>())
    }
    /// Les mots d'un ecran recu ; rien s'il est eteint, ou abime.
    pub fn deplier_ecran(&self, o: &[u8]) -> Vec<u64> {
        let Some((k, _, _)) = self.ecran().filter(|_| !o.is_empty()) else { return Vec::new() };
        let n = self.octets();
        let b = super::paquet::deplier(o, self.memoires[k].mots as usize * n).unwrap_or_default();
        b.chunks_exact(n).map(|c| c.iter().fold(0, |x, o| x << 8 | *o as u64)).collect()
    }
}
