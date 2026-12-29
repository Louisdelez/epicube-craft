//! Des operations aux vraies portes : chaque bit devient des inverseurs, des NON-ET, des NON-OU et des aiguillages (deux transistors
//! tete-beche qui laissent passer l'un ou l'autre fil). On y compte les transistors, et combien de portes un signal traverse au pire.
use super::puce::*;
use std::collections::HashMap;

pub type Bit = u32;
/// Les deux premiers bits : toujours zero, toujours un.
pub const ZERO: Bit = 0;
pub const UNITE: Bit = 1;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Porte {
    Non(Bit),
    NonEt(Bit, Bit),
    NonOu(Bit, Bit),
    /// c ? a : b
    Aiguille(Bit, Bit, Bit),
}
impl Porte {
    pub fn transistors(&self) -> u32 {
        match self {
            Porte::Non(_) => 2,
            _ => 4,
        }
    }
    /// Son retard, compte en inverseurs : deux transistors en serie passent moins bien le courant.
    fn retard(&self) -> f32 {
        match self {
            Porte::Non(_) => 1.0,
            Porte::NonEt(..) => 1.2,
            Porte::NonOu(..) => 1.5,
            Porte::Aiguille(..) => 1.1,
        }
    }
}

/// Un tas de portes, dans l'ordre ou elles se lisent.
#[derive(Default)]
pub struct Portes {
    pub l: Vec<(Porte, Bit)>,
    /// Quand chaque bit se pose, au pire, compte en inverseurs.
    pub quand: Vec<f32>,
    deja: HashMap<Porte, Bit>,
}

impl Portes {
    pub fn neuf() -> Portes {
        Portes { l: Vec::new(), quand: vec![0.0; 2], deja: HashMap::new() }
    }
    pub fn bit(&mut self) -> Bit {
        self.quand.push(0.0);
        self.quand.len() as Bit - 1
    }
    fn porte(&mut self, p: Porte) -> Bit {
        if let Some(b) = self.deja.get(&p) {
            return *b;
        }
        let q = |b: Bit| self.quand[b as usize];
        let t = match p {
            Porte::Non(a) => q(a),
            Porte::NonEt(a, b) | Porte::NonOu(a, b) => q(a).max(q(b)),
            Porte::Aiguille(c, a, b) => q(a).max(q(b)).max(q(c) + 1.0),
        } + p.retard();
        self.quand.push(t);
        let s = self.quand.len() as Bit - 1;
        self.l.push((p, s));
        self.deja.insert(p, s);
        s
    }
    pub fn non(&mut self, a: Bit) -> Bit {
        if a <= UNITE {
            return 1 - a;
        }
        // Deux inverseurs de suite ne servent a rien.
        if let Some((Porte::Non(x), _)) = self.l.iter().rev().take(64).find(|x| x.1 == a) {
            return *x;
        }
        self.porte(Porte::Non(a))
    }
    pub fn et(&mut self, a: Bit, b: Bit) -> Bit {
        match (a.min(b), a.max(b)) {
            (ZERO, _) => ZERO,
            (UNITE, x) => x,
            (x, y) if x == y => x,
            (x, y) => {
                let n = self.porte(Porte::NonEt(x, y));
                self.porte(Porte::Non(n))
            }
        }
    }
    pub fn ou(&mut self, a: Bit, b: Bit) -> Bit {
        match (a.min(b), a.max(b)) {
            (ZERO, x) => x,
            (UNITE, _) => UNITE,
            (x, y) if x == y => x,
            (x, y) => {
                let n = self.porte(Porte::NonOu(x, y));
                self.porte(Porte::Non(n))
            }
        }
    }
    pub fn choix(&mut self, c: Bit, a: Bit, b: Bit) -> Bit {
        match (c, a, b) {
            (ZERO, _, _) => b,
            (UNITE, _, _) => a,
            _ if a == b => a,
            (_, UNITE, ZERO) => c,
            (_, ZERO, UNITE) => self.non(c),
            (_, UNITE, _) => self.ou(c, b),
            (_, _, ZERO) => self.et(c, a),
            (_, ZERO, _) => {
                let n = self.non(c);
                self.et(n, b)
            }
            (_, _, UNITE) => {
                let n = self.non(c);
                self.ou(n, a)
            }
            _ => {
                // Le complement de la commande sert aux deux moities de l'aiguillage.
                self.non(c);
                self.porte(Porte::Aiguille(c, a, b))
            }
        }
    }
    pub fn oux(&mut self, a: Bit, b: Bit) -> Bit {
        let n = self.non(b);
        self.choix(a, n, b)
    }
    fn arbre(&mut self, l: &[Bit], f: fn(&mut Portes, Bit, Bit) -> Bit) -> Bit {
        match l {
            [x] => *x,
            _ => {
                let (a, b) = l.split_at(l.len() / 2);
                let (a, b) = (self.arbre(a, f), self.arbre(b, f));
                f(self, a, b)
            }
        }
    }
    /// L'addition, chiffre par chiffre, la retenue de main en main : la somme, et la derniere retenue.
    fn somme(&mut self, a: &[Bit], b: &[Bit], mut r: Bit, garde: bool) -> (Vec<Bit>, Bit) {
        let mut s = Vec::new();
        for (k, (x, y)) in a.iter().zip(b).enumerate() {
            let p = self.oux(*x, *y);
            if garde {
                let v = self.oux(p, r);
                s.push(v);
            }
            r = self.choix(p, r, *x);
            // Tous les quatre aiguillages, le signal se refait une force.
            if k % 4 == 3 && k + 1 < a.len() && r > UNITE {
                let n = self.porte(Porte::Non(r));
                r = self.porte(Porte::Non(n));
            }
        }
        (s, r)
    }
    /// L'arbre d'aiguillages d'une table : `s` choisit, du bit de poids fort au plus faible.
    fn table(&mut self, s: &[Bit], voies: &[&[Bit]], bit: usize) -> Bit {
        if voies.iter().all(|v| v[bit] == voies[0][bit]) {
            return voies[0][bit];
        }
        let (haut, reste) = s.split_last().unwrap();
        let (bas, dessus) = voies.split_at(voies.len() / 2);
        let (a, b) = (self.table(reste, dessus, bit), self.table(reste, bas, bit));
        self.choix(*haut, a, b)
    }

    /// Les portes d'une operation. `de` : les bits de chaque fil. Rend None pour une lecture de memoire.
    pub fn fondre(&mut self, o: &Op, ls: u8, de: &dyn Fn(Net) -> Vec<Bit>, table: &[Net]) -> Option<Vec<Bit>> {
        let a = if o.a == RIEN { Vec::new() } else { de(o.a) };
        let b = if o.b == RIEN { Vec::new() } else { de(o.b) };
        let c = if o.c == RIEN { ZERO } else { de(o.c)[0] };
        let ls = ls as usize;
        let signe = |l: &[Bit], f: &mut Portes| {
            let mut l = l.to_vec();
            let h = l.len() - 1;
            l[h] = f.non(l[h]);
            l
        };
        Some(match o.q {
            Quoi::Non => a.iter().map(|x| self.non(*x)).collect(),
            Quoi::Et => a.iter().zip(&b).map(|(x, y)| self.et(*x, *y)).collect(),
            Quoi::Ou => a.iter().zip(&b).map(|(x, y)| self.ou(*x, *y)).collect(),
            Quoi::Oux => a.iter().zip(&b).map(|(x, y)| self.oux(*x, *y)).collect(),
            Quoi::Plus => self.somme(&a, &b, c, true).0,
            Quoi::Moins => {
                let n: Vec<Bit> = b.iter().map(|y| self.non(*y)).collect();
                self.somme(&a, &n, UNITE, true).0
            }
            Quoi::Egal => {
                let l: Vec<Bit> = a.iter().zip(&b).map(|(x, y)| {
                    let d = self.oux(*x, *y);
                    self.non(d)
                }).collect();
                vec![self.arbre(&l, Portes::et)]
            }
            Quoi::Petit | Quoi::PetitS => {
                let (a, b) = if o.q == Quoi::PetitS { (signe(&a, self), signe(&b, self)) } else { (a, b) };
                let n: Vec<Bit> = b.iter().map(|y| self.non(*y)).collect();
                let (_, r) = self.somme(&a, &n, UNITE, false);
                vec![self.non(r)]
            }
            Quoi::Choix => a.iter().zip(&b).map(|(x, y)| self.choix(c, *x, *y)).collect(),
            Quoi::Tranche => a[o.k as usize..o.k as usize + ls].to_vec(),
            Quoi::Colle => b.iter().chain(&a).copied().collect(),
            Quoi::Repete => vec![a[0]; ls],
            Quoi::Un => vec![self.arbre(&a, Portes::ou)],
            Quoi::Tous => vec![self.arbre(&a, Portes::et)],
            Quoi::Impair => vec![self.arbre(&a, Portes::oux)],
            Quoi::Gauche | Quoi::Droite => {
                let mut v = a;
                for (k, s) in b.iter().enumerate() {
                    let d = 1usize.checked_shl(k as u32).unwrap_or(usize::MAX);
                    v = (0..ls).map(|i| {
                        let autre = if o.q == Quoi::Gauche { i.checked_sub(d) } else { i.checked_add(d).filter(|j| *j < ls) };
                        self.choix(*s, autre.map_or(ZERO, |j| v[j]), v[i])
                    }).collect();
                }
                v
            }
            Quoi::Selon => {
                let voies: Vec<Vec<Bit>> = table.iter().map(|n| if *n == RIEN { b.clone() } else { de(*n) }).collect();
                let voies: Vec<&[Bit]> = voies.iter().map(|v| v.as_slice()).collect();
                (0..ls).map(|i| self.table(&a, &voies, i)).collect()
            }
            Quoi::Lit | Quoi::Bus | Quoi::Sonde | Quoi::Table => return None,
        })
    }
    pub fn transistors(&self) -> u32 {
        self.l.iter().map(|p| p.0.transistors()).sum()
    }
}

/// Une bascule d'un bit : deux verrous l'un derriere l'autre, chacun un aiguillage et deux inverseurs, et l'horloge des deux cotes.
pub const BASCULE: u32 = 20;
/// Garder ou prendre : un aiguillage de plus.
pub const GARDE: u32 = 4;

/// Ce que demande une operation : ses transistors, son retard (en inverseurs) et ses portes.
#[derive(Clone, Copy, Debug, Default)]
pub struct Poids {
    pub transistors: u32,
    pub retard: f32,
    pub portes: u32,
}

pub fn peser(p: &Puce, o: &Op) -> Poids {
    if o.q == Quoi::Lit {
        let m = &p.memoires[o.k as usize];
        // L'adresse se decode, la ligne s'ouvre, une longue colonne se decharge.
        let bits = m.mots as f32 * m.largeur as f32;
        return Poids { transistors: 0, retard: 2.0 + 1.2 * (m.mots as f32).log2() + 0.5 * bits.sqrt(), portes: 1 };
    }
    let mut g = Portes::neuf();
    let mut bits: HashMap<Net, Vec<Bit>> = HashMap::new();
    for n in p.lus(o) {
        let fixe = p.fixes.iter().find(|x| x.0 == n).map(|x| x.1);
        let l = p.largeur(n);
        bits.entry(n).or_insert_with(|| (0..l).map(|k| match fixe {
            Some(v) => (v >> k & 1) as Bit,
            None => g.bit(),
        }).collect());
    }
    let vide = Vec::new();
    let table = if o.q == Quoi::Selon { &p.tables[o.k as usize] } else { &vide };
    let s = g.fondre(o, p.largeur(o.s), &|n| bits[&n].clone(), table).unwrap();
    Poids { transistors: g.transistors(), retard: s.iter().map(|b| g.quand[*b as usize]).fold(0.0, f32::max), portes: g.l.len() as u32 }
}

/// Une memoire : ses transistors, et l'aire de ses cases (en carres d'un trait de cote).
pub fn memoire(m: &Memoire) -> (u32, f64) {
    let bits = m.mots as f64 * m.largeur as f64;
    // Chaque lecture ou ecriture de plus en meme temps demande deux transistors par bit, et son decodeur.
    let acces = (m.lectures.max(1) + m.ecrit.len() as u32).max(1);
    let plus = acces.saturating_sub(2) as f64;
    let (par_bit, carre) = match m.genre {
        Genre::Vive => (6.0 + 2.0 * plus, 130.0 + 40.0 * plus),
        Genre::Morte => (1.0, 12.0),
        Genre::Durable => (2.0, 40.0),
        Genre::Ecran { .. } => (8.0, 0.0),
    };
    let autour = acces.min(8) as f64 * (4.0 * m.mots as f64 / if m.genre == Genre::Vive && m.mots <= 64 { 1.0 } else { 8.0 } + 12.0 * m.largeur as f64);
    ((bits * par_bit + autour) as u32, bits * carre)
}

/// Toute une puce en portes, pour la suivre porte par porte : ce que le jeu ne fait que dans ses essais.
pub struct EnPortes {
    pub g: Portes,
    pub bits: HashMap<Net, Vec<Bit>>,
    /// Les operations qui restent entieres : les lectures de memoire, et ou elles tombent dans l'ordre des portes.
    pub lit: Vec<(usize, Op)>,
}
impl EnPortes {
    pub fn de(p: &Puce) -> EnPortes {
        let mut g = Portes::neuf();
        let mut bits: HashMap<Net, Vec<Bit>> = p.fixes.iter().map(|(n, v)| (*n, (0..p.largeur(*n)).map(|k| (v >> k & 1) as Bit).collect())).collect();
        let faits: std::collections::HashSet<Net> = p.ops.iter().map(|o| o.s).collect();
        for n in 0..p.largeurs.len() as Net {
            if !faits.contains(&n) {
                bits.entry(n).or_insert_with(|| (0..p.largeurs[n as usize]).map(|_| g.bit()).collect());
            }
        }
        let mut lit = Vec::new();
        let vide = Vec::new();
        for o in &p.ops {
            let table = if o.q == Quoi::Selon { &p.tables[o.k as usize] } else { &vide };
            let s = g.fondre(o, p.largeur(o.s), &|n| bits[&n].clone(), table);
            let s = s.unwrap_or_else(|| {
                lit.push((g.l.len(), *o));
                (0..p.largeur(o.s)).map(|_| g.bit()).collect()
            });
            bits.insert(o.s, s);
        }
        EnPortes { g, bits, lit }
    }
    pub fn lire(&self, v: &[bool], n: Net) -> u64 {
        self.bits[&n].iter().enumerate().map(|(k, b)| (v[*b as usize] as u64) << k).sum()
    }
    pub fn poser(&self, v: &mut [bool], n: Net, x: u64) {
        for (k, b) in self.bits[&n].iter().enumerate() {
            if *b > UNITE {
                v[*b as usize] = x >> k & 1 != 0;
            }
        }
    }
    /// Toutes les portes, une fois, dans l'ordre. `v[1]` doit etre vrai.
    pub fn passer(&self, v: &mut [bool], memoire: &dyn Fn(u32, u64) -> u64) {
        let mut j = 0;
        for k in 0..=self.g.l.len() {
            while j < self.lit.len() && self.lit[j].0 == k {
                let o = self.lit[j].1;
                let x = memoire(o.k, self.lire(v, o.a));
                self.poser(v, o.s, x);
                j += 1;
            }
            let Some((p, s)) = self.g.l.get(k) else { break };
            let q = |b: Bit| v[b as usize];
            v[*s as usize] = match *p {
                Porte::Non(a) => !q(a),
                Porte::NonEt(a, b) => !(q(a) && q(b)),
                Porte::NonOu(a, b) => !(q(a) || q(b)),
                Porte::Aiguille(c, a, b) => if q(c) { q(a) } else { q(b) },
            };
        }
    }
}
