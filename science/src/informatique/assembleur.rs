//! L'assembleur : chaque ligne d'un programme devient les bits d'une instruction. Rien n'y est fait pour un processeur plutot qu'un
//! autre : c'est le jeu d'instructions, ecrit lui aussi, qui dit quels mots existent et quels bits ils donnent. Un joueur qui dessine son
//! propre processeur ecrit le sien.
//!
//! ```text
//! mots 16                                        // seize bits par mot
//! registres r0 r1 r2 r3                          // leur numero est leur rang
//! instruction ajoute d.r, a.r, n.s6 = 0x1 d a n  // .r registre, .6 nombre, .s6 signe, .p9 saut court, .b13 bits du bas
//! ```
use super::masque::{erreur, mots, nu, Erreur, Lecteur, Mot};
use super::puce::masque_de;
use std::collections::HashMap;

type R<T> = Result<T, Erreur>;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Sorte {
    Registre,
    Nombre(u8),
    Signe(u8),
    /// L'ecart jusqu'a l'instruction visee, compte depuis la suivante.
    Pas(u8),
    /// Les bits du bas d'une adresse ; ceux du haut doivent etre les memes qu'ici.
    Bas(u8),
}
#[derive(Clone, Debug)]
enum Modele {
    Signe(&'static str),
    Trou(String, Sorte),
}
#[derive(Clone, Debug)]
enum Champ {
    Bits(u64, u8),
    /// Un operande : tout, ou une tranche.
    Trou(String, Option<(u8, u8)>),
}
#[derive(Clone, Debug)]
struct Instruction {
    nom: String,
    modele: Vec<Modele>,
    mots: Vec<Vec<Champ>>,
}

/// Un jeu d'instructions.
#[derive(Clone, Debug, Default)]
pub struct Jeu {
    pub bits: u8,
    registres: HashMap<String, u64>,
    large: u8,
    l: Vec<Instruction>,
}

impl Jeu {
    pub fn lire(texte: &str) -> R<Jeu> {
        let mut j = Jeu { bits: 16, ..Default::default() };
        let mut l = Lecteur { l: mots(texte)?, i: 0 };
        while !l.fini() {
            l.sauter_fins();
            if l.fini() {
                break;
            }
            j.phrase(&mut l)?;
            l.fin()?;
        }
        Ok(j)
    }
    /// Lit `mots`, `registres` ou `instruction` ; rend faux si la ligne parle d'autre chose.
    fn phrase(&mut self, l: &mut Lecteur) -> R<bool> {
        let ligne = l.ligne();
        if l.si_mot("mots") {
            let Mot::Nombre(b @ 4..=64, _) = l.prend() else { return erreur(ligne, "Un fil a de 1 à 64 bits, pas {}.", "?") };
            self.bits = b as u8;
        } else if l.si_mot("registres") {
            let mut k = 0;
            while let Mot::Nom(n) = l.voit().clone() {
                l.i += 1;
                if l.si("=") {
                    let Mot::Nombre(x, _) = l.prend() else { return erreur(ligne, "Il manque une valeur ici.", "") };
                    k = x;
                }
                self.registres.insert(nu(&n), k);
                self.large = self.large.max((64 - k.leading_zeros()).max(1) as u8);
                k += 1;
            }
        } else if l.si_mot("instruction") {
            let mut i = Instruction { nom: nu(&l.nom()?), modele: Vec::new(), mots: vec![Vec::new()] };
            while !l.si("=") {
                match l.prend() {
                    Mot::Nom(n) => {
                        l.veut(".")?;
                        let s = match l.prend() {
                            Mot::Nom(x) if x == "r" => Sorte::Registre,
                            Mot::Nombre(b @ 1..=64, _) => Sorte::Nombre(b as u8),
                            Mot::Nom(x) => {
                                let (t, b) = x.split_at(1);
                                match (t, b.parse::<u8>()) {
                                    ("s", Ok(b @ 1..=64)) => Sorte::Signe(b),
                                    ("p", Ok(b @ 1..=64)) => Sorte::Pas(b),
                                    ("b", Ok(b @ 1..=64)) => Sorte::Bas(b),
                                    _ => return erreur(ligne, "Le mot {} ne commence aucune phrase connue.", x),
                                }
                            }
                            _ => return erreur(ligne, "Il faut un nom ici.", ""),
                        };
                        i.modele.push(Modele::Trou(n, s));
                    }
                    Mot::Signe(s) => i.modele.push(Modele::Signe(s)),
                    _ => return erreur(ligne, "Il manque « {} ».", "="),
                }
            }
            loop {
                match l.voit().clone() {
                    Mot::Nombre(v, Some(b)) => {
                        l.i += 1;
                        i.mots.last_mut().unwrap().push(Champ::Bits(v, b));
                    }
                    Mot::Nombre(..) => return erreur(ligne, "Ce nombre doit dire sa largeur : 0b0, 0x00.", ""),
                    Mot::Nom(n) => {
                        l.i += 1;
                        let mut t = None;
                        if l.si("[") {
                            let Mot::Nombre(h, _) = l.prend() else { return erreur(ligne, "Il manque une valeur ici.", "") };
                            let b = if l.si("..") { match l.prend() {
                                Mot::Nombre(b, _) => b,
                                _ => return erreur(ligne, "Il manque une valeur ici.", ""),
                            } } else { h };
                            l.veut("]")?;
                            t = Some((h.min(63) as u8, b.min(h.min(63)) as u8));
                        }
                        i.mots.last_mut().unwrap().push(Champ::Trou(n, t));
                    }
                    Mot::Signe(";") => {
                        l.i += 1;
                        i.mots.push(Vec::new());
                    }
                    _ => break,
                }
            }
            for m in &i.mots {
                let large: u32 = m.iter().map(|c| match c {
                    Champ::Bits(_, b) => *b as u32,
                    Champ::Trou(_, Some((h, b))) => (h - b + 1) as u32,
                    Champ::Trou(n, None) => i.modele.iter().find_map(|m| match m {
                        Modele::Trou(x, s) if x == n => Some(match s {
                            Sorte::Registre => self.large,
                            Sorte::Nombre(b) | Sorte::Signe(b) | Sorte::Pas(b) | Sorte::Bas(b) => *b,
                        } as u32),
                        _ => None,
                    }).unwrap_or(1000),
                }).sum();
                if large != self.bits as u32 {
                    return erreur(ligne, "Cette instruction n'a pas le bon nombre de bits : {}.", format!("{} / {}", large, self.bits));
                }
            }
            self.l.push(i);
        } else {
            return Ok(false);
        }
        Ok(true)
    }
}

#[derive(Clone, Debug)]
enum E {
    Nombre(u64),
    Nom(String),
    Ici,
    Un(&'static str, Box<E>),
    Deux(&'static str, Box<E>, Box<E>),
}

struct Table<'a> {
    noms: &'a HashMap<String, u64>,
    manque: std::cell::RefCell<Option<String>>,
}
impl E {
    fn vaut(&self, t: &Table, ici: u64) -> u64 {
        match self {
            E::Nombre(v) => *v,
            E::Ici => ici,
            E::Nom(n) => t.noms.get(n).copied().unwrap_or_else(|| {
                t.manque.borrow_mut().get_or_insert(n.clone());
                0
            }),
            E::Un(s, a) => {
                let a = a.vaut(t, ici);
                match *s {
                    "-" => a.wrapping_neg(),
                    _ => !a,
                }
            }
            E::Deux(s, a, b) => {
                let (a, b) = (a.vaut(t, ici), b.vaut(t, ici));
                match *s {
                    "+" => a.wrapping_add(b),
                    "-" => a.wrapping_sub(b),
                    "*" => a.wrapping_mul(b),
                    "/" => a.checked_div(b).unwrap_or(0),
                    "%" => a.checked_rem(b).unwrap_or(0),
                    "&" => a & b,
                    "|" => a | b,
                    "^" => a ^ b,
                    "<<" => a.checked_shl(b as u32).unwrap_or(0),
                    _ => a.checked_shr(b as u32).unwrap_or(0),
                }
            }
        }
    }
}
fn ex(l: &mut Lecteur, rang: usize) -> R<E> {
    const RANGS: [&[&str]; 6] = [&["|"], &["^"], &["&"], &["<<", ">>"], &["+", "-"], &["*", "/", "%"]];
    if l.i > 4_000_000 {
        return erreur(l.ligne(), "Le texte est trop long.", "");
    }
    let Some(s) = RANGS.get(rang) else {
        let ligne = l.ligne();
        return match l.prend() {
            Mot::Nombre(v, _) => Ok(E::Nombre(v)),
            Mot::Nom(n) => Ok(E::Nom(n)),
            Mot::Signe("$") => Ok(E::Ici),
            Mot::Signe(s @ ("-" | "~")) => Ok(E::Un(s, Box::new(ex(l, rang)?))),
            Mot::Signe("(") => {
                let e = ex(l, 0)?;
                l.veut(")")?;
                Ok(e)
            }
            _ => erreur(ligne, "Il manque une valeur ici.", ""),
        };
    };
    let mut a = ex(l, rang + 1)?;
    while let Some(o) = s.iter().copied().find(|o| l.si(o)) {
        a = E::Deux(o, Box::new(a), Box::new(ex(l, rang + 1)?));
    }
    Ok(a)
}

#[derive(Debug)]
enum Phrase {
    Etiquette(String),
    Mots(Vec<E>),
    Place(E),
    A(E),
    Const(String, E),
    /// Les facons de l'ecrire qui conviennent : l'instruction, et ses operandes.
    Ordre(Vec<(usize, Vec<(String, E)>)>),
}

/// Ce que rend l'assembleur : les mots, et l'adresse de chaque nom.
#[derive(Clone, Debug, Default)]
pub struct Objet {
    pub mots: Vec<u64>,
    pub noms: HashMap<String, u64>,
    /// La ligne du texte d'ou vient chaque mot.
    pub lignes: Vec<u32>,
}

/// Le code d'une lettre dans l'ordinateur : l'ASCII, puis les lettres et les signes que la police ajoute.
pub const LETTRES: &str = "àâçéèêëîïôùûü°«»×÷←→↑↓█▒";
pub fn code(c: char) -> u64 {
    match c {
        ' '..='~' | '\n' | '\0' => c as u64,
        c => LETTRES.chars().position(|x| x == c).map_or('?' as u64, |k| 128 + k as u64),
    }
}

/// Traduit un programme. `jeu` : les instructions que l'on a deja ; le texte peut en ajouter, ou dire les siennes.
pub fn traduire(texte: &str, jeu: &Jeu) -> R<Objet> {
    let mut jeu = jeu.clone();
    let mut l = Lecteur { l: mots(texte)?, i: 0 };
    let mut p: Vec<(Phrase, usize)> = Vec::new();
    loop {
        l.sauter_fins();
        if l.fini() {
            break;
        }
        let ligne = l.ligne();
        if l.si_mot("machine") {
            // Un autre processeur : on oublie les instructions du premier.
            jeu = Jeu { bits: 16, ..Default::default() };
        } else if jeu.phrase(&mut l)? {
        } else if matches!(l.apres(), Mot::Signe(":")) {
            p.push((Phrase::Etiquette(l.nom()?), ligne));
            l.i += 1;
            continue;
        } else if l.si_mot("mot") {
            let mut v = Vec::new();
            loop {
                if let Mot::Texte(t) = l.voit().clone() {
                    l.i += 1;
                    v.extend(t.chars().map(|c| E::Nombre(code(c))));
                } else {
                    v.push(ex(&mut l, 0)?);
                }
                if !l.si(",") {
                    break;
                }
            }
            p.push((Phrase::Mots(v), ligne));
        } else if l.si_mot("place") {
            p.push((Phrase::Place(ex(&mut l, 0)?), ligne));
        } else if l.si_mot("adresse") {
            p.push((Phrase::A(ex(&mut l, 0)?), ligne));
        } else if l.si_mot("const") {
            let n = l.nom()?;
            l.veut("=")?;
            p.push((Phrase::Const(n, ex(&mut l, 0)?), ligne));
        } else {
            let nom = l.nom()?;
            let sans = nu(&nom);
            let debut = l.i;
            let (mut bons, mut fin) = (Vec::new(), debut);
            let mut connu = false;
            for (k, i) in jeu.l.iter().enumerate().filter(|x| x.1.nom == sans) {
                connu = true;
                l.i = debut;
                if let Some(o) = convient(&mut l, i, &jeu) {
                    bons.push((k, o));
                    fin = l.i;
                }
            }
            if !connu {
                return erreur(ligne, "Le mot {} ne commence aucune phrase connue.", nom);
            }
            if bons.is_empty() {
                return erreur(ligne, "{} ne s'écrit pas ainsi.", nom);
            }
            l.i = fin;
            p.push((Phrase::Ordre(bons), ligne));
        }
        l.fin()?;
    }
    // Un nom peut servir avant d'etre dit : on recommence jusqu'a ce que plus rien ne bouge.
    let mut noms: HashMap<String, u64> = HashMap::new();
    for tour in 0..40 {
        let t = Table { noms: &noms, manque: Default::default() };
        let mut neufs = HashMap::new();
        let mut o = Objet::default();
        let mut rate: Option<Erreur> = None;
        let masque = masque_de(jeu.bits);
        for (x, ligne) in &p {
            let n = o.mots.len() as u64;
            let mut dit = |nom: &str, v: u64| if neufs.insert(nom.to_string(), v).is_some() { erreur(*ligne, "Le nom {} sert déjà.", nom) } else { Ok(()) };
            match x {
                Phrase::Etiquette(nom) => dit(nom, n)?,
                Phrase::Const(nom, e) => dit(nom, e.vaut(&t, n))?,
                Phrase::Mots(v) => {
                    let base = n;
                    o.mots.extend(v.iter().enumerate().map(|(k, e)| e.vaut(&t, base + k as u64) & masque));
                }
                Phrase::Place(e) => {
                    let k = e.vaut(&t, n).min(1 << 20);
                    o.mots.resize((n + k) as usize, 0);
                }
                Phrase::A(e) => {
                    let k = e.vaut(&t, n);
                    if k < n || k > 1 << 20 {
                        return erreur(*ligne, "L'adresse {} est déjà prise.", k);
                    }
                    o.mots.resize(k as usize, 0);
                }
                Phrase::Ordre(l) => {
                    let mut dernier = None;
                    let mut fait = false;
                    for (k, args) in l {
                        // Au debut, quand un nom manque encore, on compte la facon la plus longue.
                        match coder(&jeu, &jeu.l[*k], args, &t, n) {
                            Ok(m) => {
                                o.mots.extend(m);
                                fait = true;
                                break;
                            }
                            Err(v) => dernier = Some(v),
                        }
                    }
                    if !fait {
                        rate.get_or_insert(Erreur { ligne: *ligne, quoi: "Le nombre {} ne tient pas dans ce fil.", mot: (dernier.unwrap_or(0) as i64).to_string() });
                        o.mots.push(0);
                    }
                }
            }
            o.lignes.resize(o.mots.len(), *ligne as u32);
        }
        let manque = t.manque.into_inner();
        if neufs == noms {
            if let Some(n) = manque {
                let ligne = p.iter().find(|x| nomme(&x.0, &n)).map_or(1, |x| x.1);
                return erreur(ligne, "Le nom {} n'est pas connu.", n);
            }
            if let Some(e) = rate {
                return Err(e);
            }
            o.noms = noms;
            return Ok(o);
        }
        // Une etiquette ne recule plus apres quelques tours : sinon deux sauts pourraient se courir apres sans fin.
        if tour > 8 {
            for (n, v) in &mut neufs {
                *v = (*v).max(noms.get(n).copied().unwrap_or(0));
            }
        }
        noms = neufs;
    }
    erreur(1, "Le texte est trop long.", "")
}

fn nomme(p: &Phrase, n: &str) -> bool {
    fn dans(e: &E, n: &str) -> bool {
        match e {
            E::Nom(x) => x == n,
            E::Un(_, a) => dans(a, n),
            E::Deux(_, a, b) => dans(a, n) || dans(b, n),
            _ => false,
        }
    }
    match p {
        Phrase::Mots(l) => l.iter().any(|e| dans(e, n)),
        Phrase::Place(e) | Phrase::A(e) | Phrase::Const(_, e) => dans(e, n),
        Phrase::Ordre(l) => l.iter().any(|x| x.1.iter().any(|e| dans(&e.1, n))),
        Phrase::Etiquette(_) => false,
    }
}

/// La ligne suit-elle ce modele ? Rend ses operandes.
fn convient(l: &mut Lecteur, i: &Instruction, jeu: &Jeu) -> Option<Vec<(String, E)>> {
    let mut o = Vec::new();
    for m in &i.modele {
        match m {
            Modele::Signe(s) => {
                if !l.si(s) {
                    return None;
                }
            }
            Modele::Trou(n, Sorte::Registre) => {
                let Mot::Nom(x) = l.voit() else { return None };
                let k = *jeu.registres.get(&nu(x))?;
                l.i += 1;
                o.push((n.clone(), E::Nombre(k)));
            }
            Modele::Trou(n, _) => {
                if matches!(l.voit(), Mot::Nom(x) if jeu.registres.contains_key(&nu(x))) {
                    return None;
                }
                o.push((n.clone(), ex(l, 0).ok()?));
            }
        }
    }
    (l.fini() || matches!(l.voit(), Mot::Fin | Mot::Signe(";" | "}"))).then_some(o)
}

fn coder(jeu: &Jeu, i: &Instruction, args: &[(String, E)], t: &Table, ici: u64) -> Result<Vec<u64>, u64> {
    let m = masque_de(jeu.bits);
    let mut v: HashMap<&str, (u64, u8)> = HashMap::new();
    for x in &i.modele {
        let Modele::Trou(n, s) = x else { continue };
        let brut = args.iter().find(|a| a.0 == *n).unwrap().1.vaut(t, ici);
        // Un nombre du texte est signe ou non, sur la largeur d'un mot.
        let val = brut & m;
        let signe = ((val << (64 - jeu.bits)) as i64) >> (64 - jeu.bits);
        let tient = |x: i64, b: u8| b >= 63 || (-(1i64 << (b - 1))..1i64 << (b - 1)).contains(&x);
        let (x, b) = match *s {
            Sorte::Registre => (val, jeu.large),
            Sorte::Nombre(b) => {
                if val > masque_de(b) {
                    return Err(brut);
                }
                (val, b)
            }
            Sorte::Signe(b) => {
                if !tient(signe, b) {
                    return Err(brut);
                }
                (val & masque_de(b), b)
            }
            Sorte::Pas(b) => {
                let d = val as i64 - ici as i64 - 1;
                if !tient(d, b) {
                    return Err(brut);
                }
                (d as u64 & masque_de(b), b)
            }
            Sorte::Bas(b) => {
                if val >> b != ici >> b {
                    return Err(brut);
                }
                (val & masque_de(b), b)
            }
        };
        v.insert(n, (x, b));
    }
    Ok(i.mots.iter().map(|c| c.iter().fold(0u64, |a, c| match c {
        Champ::Bits(x, b) => a << b | x & masque_de(*b),
        Champ::Trou(n, None) => {
            let (x, b) = v[n.as_str()];
            a << b | x
        }
        Champ::Trou(n, Some((h, b))) => a << (h - b + 1) | v[n.as_str()].0 >> b & masque_de(h - b + 1),
    })).collect())
}
