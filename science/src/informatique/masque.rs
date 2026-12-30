//! Le langage des masques : le dessin d'une puce, ecrit. On y dit ce que chaque fil vaut, ce que chaque registre retient au prochain
//! battement ; le noyau en fait des portes. Rien n'y est tout fait, sinon ce que le silicium sait faire : une bascule, une case de
//! memoire, une capacite qui se charge.
//!
//! ```text
//! puce Compteur
//! plus @ 1
//! moins @ 2
//! entree h @ 3, raz
//! sortie q[8]
//! registre n[8] a h            // il change quand h monte
//! n <- raz ? 0 : n + 1
//! q = n
//! ```
use super::puce::*;
use std::collections::{BTreeMap, HashMap};

/// Ce qui ne va pas, et a quelle ligne. `quoi` : une phrase du jeu, `mot` : ce qu'on y met.
#[derive(Clone, Debug, PartialEq)]
pub struct Erreur {
    pub ligne: usize,
    pub quoi: &'static str,
    pub mot: String,
}
impl std::fmt::Display for Erreur {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "Ligne {} : {}", self.ligne, self.quoi.replacen("{}", &self.mot, 1))
    }
}
pub fn erreur<T>(ligne: usize, quoi: &'static str, mot: impl ToString) -> Result<T, Erreur> {
    Err(Erreur { ligne, quoi, mot: mot.to_string() })
}
type R<T> = Result<T, Erreur>;

/// Une puce trop grande pour etre dessinee ici.
const OPS_MAX: usize = 40_000;
const MOTS_MAX: u64 = 1 << 20;
const PROFOND: usize = 60;

// ---- Les mots ----

#[derive(Clone, Debug, PartialEq)]
pub enum Mot {
    Nom(String),
    /// Sa valeur, et sa largeur s'il l'a dite (0b0101, 0x00FF).
    Nombre(u64, Option<u8>),
    Texte(String),
    Signe(&'static str),
    Fin,
}

/// Sans accents ni majuscules : `Entrée` et `entree` sont le meme mot.
pub fn nu(s: &str) -> String {
    s.chars().flat_map(|c| c.to_lowercase()).map(|c| match c {
        'à' | 'â' | 'ä' => 'a',
        'é' | 'è' | 'ê' | 'ë' => 'e',
        'î' | 'ï' => 'i',
        'ô' | 'ö' => 'o',
        'ù' | 'û' | 'ü' => 'u',
        'ç' => 'c',
        c => c,
    }).collect()
}

const SIGNES: [&str; 48] = ["<<=", ">>=", "+=", "-=", "*=", "|=", "&=", "^=", "<-", "->", "<<", ">>", "==", "!=", "<=", ">=", "&&", "||", "..", "(", ")", "[", "]", "{", "}", ",", ";", ":", "?", "@", "=", "+", "-", "*", "/", "%", "&", "|", "^", "~", "!", "<", ">", ".", "#", "$", "'", "\\"];

/// Coupe un texte en mots, avec leur ligne. Une ligne finie donne `Fin`, sauf entre parentheses et crochets.
pub fn mots(texte: &str) -> R<Vec<(Mot, usize)>> {
    let mut l: Vec<(Mot, usize)> = Vec::new();
    let mut ouverts = 0i32;
    for (n, ligne) in texte.lines().enumerate() {
        let n = n + 1;
        let c: Vec<char> = ligne.chars().collect();
        // Le nom d'une puce est tout le reste de sa ligne.
        let debut = ligne.trim_start();
        if let Some(nom) = debut.strip_prefix("puce ").or_else(|| debut.strip_prefix("Puce ")) {
            l.push((Mot::Nom("puce".into()), n));
            l.push((Mot::Texte(nom.split("//").next().unwrap_or("").trim().into()), n));
            l.push((Mot::Fin, n));
            continue;
        }
        let mut i = 0;
        while i < c.len() {
            let x = c[i];
            if x.is_whitespace() {
                i += 1;
            } else if x == '/' && c.get(i + 1) == Some(&'/') {
                break;
            } else if x.is_alphabetic() || x == '_' {
                let d = i;
                while i < c.len() && (c[i].is_alphanumeric() || c[i] == '_') {
                    i += 1;
                }
                l.push((Mot::Nom(c[d..i].iter().collect()), n));
            } else if x.is_ascii_digit() {
                let base = match (x, c.get(i + 1).map(|c| c.to_ascii_lowercase())) {
                    ('0', Some('x')) => 16,
                    ('0', Some('b')) => 2,
                    _ => 10,
                };
                i += if base == 10 { 0 } else { 2 };
                let d = i;
                while i < c.len() && (c[i].is_ascii_alphanumeric() || c[i] == '_') {
                    i += 1;
                }
                let t: String = c[d..i].iter().filter(|c| **c != '_').collect();
                let Ok(v) = u64::from_str_radix(&t, base) else { return erreur(n, "Le nombre {} ne se lit pas.", c[d..i].iter().collect::<String>()) };
                let large = t.len() * if base == 16 { 4 } else { 1 };
                l.push((Mot::Nombre(v, (base != 10).then_some(large.min(64) as u8)), n));
            } else if x == '"' {
                let mut t = String::new();
                i += 1;
                loop {
                    match c.get(i) {
                        None => return erreur(n, "Il manque un guillemet.", ""),
                        Some('"') => break,
                        Some('\\') if i + 1 < c.len() => {
                            i += 1;
                            t.push(match c[i] {
                                'n' => '\n',
                                '0' => '\0',
                                x => x,
                            });
                        }
                        Some(x) => t.push(*x),
                    }
                    i += 1;
                }
                i += 1;
                l.push((Mot::Texte(t), n));
            } else if x == '\'' && c.get(i + 2) == Some(&'\'') {
                l.push((Mot::Nombre(super::assembleur::code(c[i + 1]), None), n));
                i += 3;
            } else {
                let Some(s) = SIGNES.iter().find(|s| s.chars().enumerate().all(|(k, y)| c.get(i + k) == Some(&y))) else { return erreur(n, "Le signe {} n'existe pas ici.", x) };
                i += s.chars().count();
                match *s {
                    "(" | "[" => ouverts += 1,
                    ")" | "]" => ouverts = (ouverts - 1).max(0),
                    _ => {}
                }
                l.push((Mot::Signe(s), n));
            }
        }
        // Une ligne qui finit par une virgule ou un signe attend la suite.
        let suite = matches!(l.last(), Some((Mot::Signe("," | "=" | "+" | "|" | "&" | "^" | "?" | "<-" | "->" | "{"), _)) | None);
        if ouverts == 0 && !suite {
            l.push((Mot::Fin, n));
        }
    }
    l.push((Mot::Fin, texte.lines().count().max(1)));
    Ok(l)
}

/// Une suite de mots qu'on lit un par un.
pub struct Lecteur {
    pub l: Vec<(Mot, usize)>,
    pub i: usize,
}
impl Lecteur {
    pub fn ligne(&self) -> usize {
        self.l.get(self.i.min(self.l.len() - 1)).map_or(1, |x| x.1)
    }
    pub fn voit(&self) -> &Mot {
        self.l.get(self.i).map_or(&Mot::Fin, |x| &x.0)
    }
    pub fn apres(&self) -> &Mot {
        self.l.get(self.i + 1).map_or(&Mot::Fin, |x| &x.0)
    }
    pub fn fini(&self) -> bool {
        self.i >= self.l.len()
    }
    pub fn prend(&mut self) -> Mot {
        let m = self.voit().clone();
        self.i += 1;
        m
    }
    pub fn si(&mut self, s: &str) -> bool {
        let oui = matches!(self.voit(), Mot::Signe(x) if *x == s);
        self.i += oui as usize;
        oui
    }
    pub fn si_mot(&mut self, s: &str) -> bool {
        let oui = matches!(self.voit(), Mot::Nom(x) if nu(x) == s);
        self.i += oui as usize;
        oui
    }
    pub fn veut(&mut self, s: &'static str) -> R<()> {
        if self.si(s) { Ok(()) } else { erreur(self.ligne(), "Il manque « {} ».", s) }
    }
    pub fn nom(&mut self) -> R<String> {
        match self.prend() {
            Mot::Nom(x) => Ok(x),
            _ => {
                self.i -= 1;
                erreur(self.ligne(), "Il faut un nom ici.", "")
            }
        }
    }
    pub fn sauter_fins(&mut self) {
        while !self.fini() && matches!(self.voit(), Mot::Fin | Mot::Signe(";")) {
            self.i += 1;
        }
    }
    pub fn fin(&mut self) -> R<()> {
        if self.fini() || matches!(self.voit(), Mot::Fin | Mot::Signe(";")) {
            self.i += 1;
            return Ok(());
        }
        if matches!(self.voit(), Mot::Signe("}")) {
            return Ok(());
        }
        erreur(self.ligne(), "La ligne devrait finir ici.", "")
    }
}

// ---- Les phrases ----

#[derive(Clone, Debug)]
enum E {
    Nom(String),
    Nombre(u64, Option<u8>),
    Un(&'static str, Box<Ex>),
    Deux(&'static str, Box<Ex>, Box<Ex>),
    Si(Box<Ex>, Box<Ex>, Box<Ex>),
    Selon(Box<Ex>, Vec<(Vec<Ex>, Ex)>, Option<Box<Ex>>),
    Tranche(Box<Ex>, Box<Ex>, Box<Ex>),
    Index(Box<Ex>, Box<Ex>),
    Colle(Vec<Ex>),
    Appel(String, Vec<Ex>),
}
#[derive(Clone, Debug)]
struct Ex {
    e: E,
    ligne: usize,
}

#[derive(Clone, Debug)]
struct Declare {
    nom: String,
    large: Option<Ex>,
    broche: Option<Ex>,
    ohms: Option<f64>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Sens {
    Entree,
    Sortie,
    Bus,
}

#[derive(Clone, Debug)]
enum Phrase {
    Plus(Vec<Ex>),
    Moins(Vec<Ex>),
    Port(Sens, Vec<Declare>),
    Const(String, Ex),
    Fil(Vec<Declare>, Option<Ex>),
    /// nom = valeur, si...
    Vaut(String, Ex, Option<Ex>),
    Registre(Vec<Declare>, Ex),
    Memoire { nom: String, genre: Genre, mots: Ex, large: Ex, par: Option<Ex>, horloge: Option<Ex>, contenu: Option<Vec<Ex>>, programme: bool },
    /// nom <- valeur, si... ; nom[adresse] <- valeur, si...
    Retient(String, Option<Ex>, Ex, Option<Ex>),
    Touches { nom: String, n: Ex, par: Option<Ex>, noms: String },
    Bat(String, f64),
    Eveil(String),
}

struct Bloc {
    recoit: Vec<Declare>,
    rend: Vec<Declare>,
    corps: Vec<(Phrase, usize)>,
}

#[derive(Default)]
struct Texte {
    nom: String,
    phrases: Vec<(Phrase, usize)>,
    blocs: HashMap<String, Bloc>,
}

impl Lecteur {
    fn ex(&mut self) -> R<Ex> {
        if self.i > 2_000_000 {
            return erreur(self.ligne(), "Le texte est trop long.", "");
        }
        let ligne = self.ligne();
        let c = self.binaire(0, 0)?;
        if !self.si("?") {
            return Ok(c);
        }
        let a = self.ex()?;
        self.veut(":")?;
        let b = self.ex()?;
        Ok(Ex { e: E::Si(Box::new(c), Box::new(a), Box::new(b)), ligne })
    }
    fn binaire(&mut self, rang: usize, profond: usize) -> R<Ex> {
        // Du moins serre au plus serre.
        const RANGS: [&[&str]; 9] = [&["||"], &["&&"], &["|"], &["^"], &["&"], &["==", "!="], &["<=", ">=", "<", ">"], &["<<", ">>"], &["+", "-"]];
        let Some(l) = RANGS.get(rang) else { return self.unaire(profond) };
        let mut a = self.binaire(rang + 1, profond)?;
        loop {
            let ligne = self.ligne();
            let Some(s) = l.iter().copied().find(|s| self.si(s)) else { return Ok(a) };
            let b = self.binaire(rang + 1, profond)?;
            a = Ex { e: E::Deux(s, Box::new(a), Box::new(b)), ligne };
        }
    }
    fn unaire(&mut self, profond: usize) -> R<Ex> {
        let ligne = self.ligne();
        if profond > PROFOND {
            return erreur(ligne, "Le texte est trop long.", "");
        }
        if let Some(s) = ["~", "!", "-"].into_iter().find(|s| self.si(s)) {
            return Ok(Ex { e: E::Un(s, Box::new(self.unaire(profond + 1)?)), ligne });
        }
        let mut x = match self.prend() {
            Mot::Nombre(v, l) => Ex { e: E::Nombre(v, l), ligne },
            Mot::Signe("(") => {
                let x = self.ex()?;
                self.veut(")")?;
                x
            }
            Mot::Signe("{") => {
                let mut l = Vec::new();
                loop {
                    self.sauter_fins();
                    l.push(self.ex()?);
                    self.sauter_fins();
                    if !self.si(",") {
                        break;
                    }
                }
                self.veut("}")?;
                Ex { e: E::Colle(l), ligne }
            }
            Mot::Nom(n) if nu(&n) == "selon" => {
                let x = self.ex()?;
                self.veut("{")?;
                let (mut l, mut sinon) = (Vec::new(), None);
                loop {
                    self.sauter_fins();
                    if self.si("}") {
                        break;
                    }
                    if self.si_mot("sinon") {
                        self.veut(":")?;
                        sinon = Some(Box::new(self.ex()?));
                    } else {
                        let mut cas = vec![self.ex_simple()?];
                        while self.si(",") {
                            cas.push(self.ex_simple()?);
                        }
                        self.veut(":")?;
                        l.push((cas, self.ex()?));
                    }
                    if !matches!(self.voit(), Mot::Fin | Mot::Signe(";" | "}" | ",")) {
                        return erreur(self.ligne(), "La ligne devrait finir ici.", "");
                    }
                    self.si(",");
                }
                Ex { e: E::Selon(Box::new(x), l, sinon), ligne }
            }
            Mot::Nom(n) if matches!(self.voit(), Mot::Signe("(")) => {
                self.veut("(")?;
                let mut l = Vec::new();
                while !self.si(")") {
                    l.push(self.ex()?);
                    if !self.si(",") {
                        self.veut(")")?;
                        break;
                    }
                }
                Ex { e: E::Appel(n, l), ligne }
            }
            Mot::Nom(n) => Ex { e: E::Nom(n), ligne },
            _ => {
                self.i -= 1;
                return erreur(ligne, "Il manque une valeur ici.", "");
            }
        };
        while self.si("[") {
            let a = self.ex()?;
            x = if self.si("..") {
                let b = self.ex()?;
                Ex { e: E::Tranche(Box::new(x), Box::new(a), Box::new(b)), ligne }
            } else {
                Ex { e: E::Index(Box::new(x), Box::new(a)), ligne }
            };
            self.veut("]")?;
        }
        Ok(x)
    }
    /// Une valeur sans `? :`, pour les cas d'un `selon`.
    fn ex_simple(&mut self) -> R<Ex> {
        self.binaire(2, 0)
    }
    fn declare(&mut self) -> R<Declare> {
        let nom = self.nom()?;
        let large = if self.si("[") {
            let x = self.ex()?;
            self.veut("]")?;
            Some(x)
        } else {
            None
        };
        let broche = if self.si("@") { Some(self.binaire(2, 0)?) } else { None };
        let ohms = match (self.voit().clone(), self.apres().clone()) {
            (Mot::Nombre(v, _), Mot::Nom(u)) if matches!(nu(&u).as_str(), "ohm" | "ohms") => {
                self.i += 2;
                Some(v as f64)
            }
            _ => None,
        };
        Ok(Declare { nom, large, broche, ohms })
    }
    fn declares(&mut self) -> R<Vec<Declare>> {
        let mut l = vec![self.declare()?];
        while self.si(",") {
            l.push(self.declare()?);
        }
        Ok(l)
    }
    fn liste(&mut self) -> R<Vec<Ex>> {
        let mut l = vec![self.ex()?];
        while self.si(",") {
            l.push(self.ex()?);
        }
        Ok(l)
    }
    fn si_condition(&mut self) -> R<Option<Ex>> {
        Ok(if self.si_mot("si") { Some(self.ex()?) } else { None })
    }

    fn phrase(&mut self) -> R<Phrase> {
        let ligne = self.ligne();
        let nom = self.nom()?;
        // `plus`, `moins`... ne sont des mots du langage qu'en tete de phrase, et si l'on n'y pose pas une valeur.
        if !matches!(self.voit(), Mot::Signe("=" | "<-" | "[")) {
            match nu(&nom).as_str() {
                "plus" => {
                    self.si("@");
                    return Ok(Phrase::Plus(self.liste()?));
                }
                "moins" => {
                    self.si("@");
                    return Ok(Phrase::Moins(self.liste()?));
                }
                "entree" => return Ok(Phrase::Port(Sens::Entree, self.declares()?)),
                "sortie" => return Ok(Phrase::Port(Sens::Sortie, self.declares()?)),
                "bus" => return Ok(Phrase::Port(Sens::Bus, self.declares()?)),
                "const" | "constante" => {
                    let n = self.nom()?;
                    self.veut("=")?;
                    return Ok(Phrase::Const(n, self.ex()?));
                }
                "fil" => {
                    let l = self.declares()?;
                    let e = if self.si("=") { Some(self.ex()?) } else { None };
                    return Ok(Phrase::Fil(l, e));
                }
                "registre" => {
                    let l = self.declares()?;
                    if !self.si_mot("a") {
                        return erreur(ligne, "Il manque « {} ».", "à");
                    }
                    return Ok(Phrase::Registre(l, self.ex()?));
                }
                g @ ("memoire" | "rom" | "durable" | "ecran") => {
                    let g = g.to_string();
                    let nom = self.nom()?;
                    self.veut("[")?;
                    let mots = self.ex()?;
                    self.veut("]")?;
                    if !self.si_mot("de") {
                        return erreur(ligne, "Il manque « {} ».", "de");
                    }
                    let large = self.binaire(2, 0)?;
                    let par = if self.si_mot("par") { Some(self.binaire(2, 0)?) } else { None };
                    let horloge = if self.si_mot("a") { Some(self.ex()?) } else { None };
                    let (mut contenu, mut programme) = (None, false);
                    if g != "ecran" && g != "memoire" && self.si("=") {
                        programme = self.si_mot("programme");
                        if !programme {
                            contenu = Some(self.liste()?);
                        }
                    }
                    let genre = match g.as_str() {
                        "rom" => Genre::Morte,
                        "durable" => Genre::Durable,
                        "ecran" => Genre::Ecran { par: 1 },
                        _ => Genre::Vive,
                    };
                    if horloge.is_none() && genre != Genre::Morte {
                        return erreur(ligne, "Il manque « {} ».", "à");
                    }
                    return Ok(Phrase::Memoire { nom, genre, mots, large, par, horloge, contenu, programme });
                }
                "touches" => {
                    let nom = self.nom()?;
                    self.veut("[")?;
                    let n = self.ex()?;
                    self.veut("]")?;
                    let par = if self.si_mot("par") { Some(self.binaire(2, 0)?) } else { None };
                    let noms = match self.prend() {
                        Mot::Texte(t) => t,
                        _ => {
                            self.i -= 1;
                            String::new()
                        }
                    };
                    return Ok(Phrase::Touches { nom, n, par, noms });
                }
                "oscillateur" => {
                    let nom = self.nom()?;
                    let Mot::Nombre(v, _) = self.prend() else { return erreur(ligne, "Il manque une valeur ici.", "") };
                    let k = match nu(&self.nom()?).as_str() {
                        "hz" => 1.0,
                        "khz" => 1e3,
                        "mhz" => 1e6,
                        "ghz" => 1e9,
                        u => return erreur(ligne, "L'unité {} n'existe pas : Hz, kHz, MHz ou GHz.", u),
                    };
                    return Ok(Phrase::Bat(nom, v as f64 * k));
                }
                "eveil" => return Ok(Phrase::Eveil(self.nom()?)),
                _ => {}
            }
        }
        let adresse = if self.si("[") {
            let x = self.ex()?;
            self.veut("]")?;
            Some(x)
        } else {
            None
        };
        if self.si("<-") {
            let e = self.ex()?;
            return Ok(Phrase::Retient(nom, adresse, e, self.si_condition()?));
        }
        if adresse.is_none() && self.si("=") {
            let e = self.ex()?;
            return Ok(Phrase::Vaut(nom, e, self.si_condition()?));
        }
        erreur(ligne, "Le mot {} ne commence aucune phrase connue.", nom)
    }

    fn texte(&mut self) -> R<Texte> {
        let mut t = Texte::default();
        loop {
            self.sauter_fins();
            if self.fini() {
                return Ok(t);
            }
            let ligne = self.ligne();
            if self.si_mot("puce") {
                if let Mot::Texte(x) = self.voit() {
                    t.nom = x.chars().take(40).collect();
                    self.i += 1;
                }
                continue;
            }
            if self.si_mot("bloc") {
                let nom = self.nom()?;
                self.veut("(")?;
                let recoit = if matches!(self.voit(), Mot::Signe(")")) { Vec::new() } else { self.declares()? };
                self.veut(")")?;
                self.veut("->")?;
                let rend = self.declares()?;
                self.veut("{")?;
                let mut corps = Vec::new();
                loop {
                    self.sauter_fins();
                    if self.si("}") {
                        break;
                    }
                    if self.fini() {
                        return erreur(ligne, "Il manque « {} ».", "}");
                    }
                    let n = self.ligne();
                    corps.push((self.phrase()?, n));
                    self.fin()?;
                }
                if t.blocs.insert(nom.clone(), Bloc { recoit, rend, corps }).is_some() {
                    return erreur(ligne, "Le nom {} sert déjà.", nom);
                }
                continue;
            }
            t.phrases.push((self.phrase()?, ligne));
            self.fin()?;
        }
    }
}

// ---- Du texte aux fils ----

/// Une valeur : son fil, sa largeur, et si c'est un nombre qui prend la largeur qu'on lui donne.
#[derive(Clone, Copy, Debug)]
struct Val {
    n: Net,
    l: u8,
    libre: Option<u64>,
}

#[derive(Clone)]
enum Quoi_ {
    Val(Val),
    /// Un fil dont la valeur est encore a lire : sa phrase, et son rang parmi ce que rend un bloc.
    Attend { e: Ex, large: Option<u8>, rang: usize, groupe: usize },
    /// On est en train de le lire : le fil qu'il aura, si sa largeur est dite.
    EnCours(Option<Val>),
    Memoire(usize),
}

#[derive(Default)]
struct Portee {
    noms: HashMap<String, Quoi_>,
    prefixe: String,
}

struct Fait<'a> {
    p: Puce,
    t: &'a Texte,
    deja: HashMap<Op, Net>,
    /// Les groupes de fils que rend un seul appel de bloc.
    rendus: HashMap<usize, Vec<Val>>,
    suivant: usize,
    profond: usize,
    programme: &'a [u64],
}

impl Fait<'_> {
    fn net(&mut self, l: u8) -> Net {
        self.p.largeurs.push(l);
        self.p.largeurs.len() as Net - 1
    }
    fn fixe(&mut self, v: u64, l: u8) -> Net {
        let v = v & masque_de(l);
        // Deux fois le meme nombre : le meme fil.
        if let Some((n, _)) = self.p.fixes.iter().find(|(n, x)| *x == v && self.p.largeurs[*n as usize] == l) {
            return *n;
        }
        let n = self.net(l);
        self.p.fixes.push((n, v));
        n
    }
    fn nombre(&self, n: Net) -> Option<u64> {
        self.p.fixes.iter().find(|x| x.0 == n).map(|x| x.1)
    }
    fn op(&mut self, ligne: usize, q: Quoi, l: u8, a: Net, b: Net, c: Net, k: u32) -> R<Net> {
        if self.p.ops.len() > OPS_MAX {
            return erreur(ligne, "Le texte est trop long.", "");
        }
        let largeur = |f: &Self, n: Net| if n == RIEN { 0 } else { f.p.largeurs[n as usize] };
        // Ce qui se sait d'avance n'a pas besoin de portes.
        if !matches!(q, Quoi::Lit | Quoi::Selon) {
            let (x, y, z) = (self.nombre(a), if b == RIEN { None } else { self.nombre(b) }, if c == RIEN { None } else { self.nombre(c) });
            if x.is_some() && (b == RIEN || y.is_some()) && (c == RIEN || z.is_some()) {
                let r = faire(q, x.unwrap(), y.unwrap_or(0), z.unwrap_or(0), k, largeur(self, a), l);
                return Ok(self.fixe(r, l));
            }
            let plein = masque_de(l);
            let neutre = match (q, x, y) {
                (Quoi::Et, Some(0), _) | (Quoi::Et, _, Some(0)) => Some(self.fixe(0, l)),
                (Quoi::Et, Some(v), _) if v == plein => Some(b),
                (Quoi::Et, _, Some(v)) if v == plein => Some(a),
                (Quoi::Ou | Quoi::Oux, Some(0), _) => Some(b),
                (Quoi::Ou | Quoi::Oux, _, Some(0)) => Some(a),
                (Quoi::Ou, Some(v), _) | (Quoi::Ou, _, Some(v)) if v == plein => Some(self.fixe(plein, l)),
                (Quoi::Plus, Some(0), _) if c == RIEN => Some(b),
                (Quoi::Plus | Quoi::Moins, _, Some(0)) if c == RIEN => Some(a),
                (Quoi::Choix, ..) if z.is_some() => Some(if z.unwrap() & 1 != 0 { a } else { b }),
                (Quoi::Choix, ..) if a == b => Some(a),
                (Quoi::Tranche, ..) if k == 0 && largeur(self, a) == l => Some(a),
                (Quoi::Repete | Quoi::Un | Quoi::Tous | Quoi::Impair, ..) if l == 1 && largeur(self, a) == 1 => Some(a),
                _ => None,
            };
            if let Some(n) = neutre.filter(|n| largeur(self, *n) == l) {
                return Ok(n);
            }
        }
        let o = Op { q, s: 0, a, b, c, k };
        if let Some(n) = self.deja.get(&o).filter(|n| self.p.largeurs[**n as usize] == l) {
            return Ok(*n);
        }
        let s = self.net(l);
        self.p.ops.push(Op { s, ..o });
        self.deja.insert(o, s);
        Ok(s)
    }
    /// Amene une valeur a cette largeur ; un fil trop large se refuse.
    fn a_la_largeur(&mut self, ligne: usize, v: Val, l: u8) -> R<Net> {
        if let Some(x) = v.libre {
            if x > masque_de(l) && x < (!0u64) << l.min(63) {
                return erreur(ligne, "Le nombre {} ne tient pas dans ce fil.", x);
            }
            return Ok(self.fixe(x, l));
        }
        if v.l == l {
            return Ok(v.n);
        }
        if v.l > l {
            return erreur(ligne, "La valeur est trop large : {} bits.", format!("{} > {l}", v.l));
        }
        let zero = self.fixe(0, l - v.l);
        self.op(ligne, Quoi::Colle, l, zero, v.n, RIEN, v.l as u32)
    }
    /// Deux valeurs a la meme largeur : la plus grande des deux.
    fn ensemble(&mut self, ligne: usize, a: Val, b: Val) -> R<(Net, Net, u8)> {
        let besoin = |v: Val| v.libre.map_or(v.l, |x| (64 - x.leading_zeros()).max(1) as u8);
        let l = match (a.libre, b.libre) {
            (None, None) => a.l.max(b.l),
            (None, Some(_)) => a.l,
            (Some(_), None) => b.l,
            _ => besoin(a).max(besoin(b)),
        };
        Ok((self.a_la_largeur(ligne, a, l)?, self.a_la_largeur(ligne, b, l)?, l))
    }
    fn bit(&mut self, ligne: usize, v: Val) -> R<Net> {
        let n = if let Some(x) = v.libre { self.fixe(x, 64) } else { v.n };
        let l = self.p.largeurs[n as usize];
        if l == 1 { Ok(n) } else { self.op(ligne, Quoi::Un, 1, n, RIEN, RIEN, 0) }
    }
    fn val(&self, n: Net) -> Val {
        Val { n, l: self.p.largeurs[n as usize], libre: None }
    }

    /// Un nombre connu des maintenant : une largeur, un numero de broche, un cas.
    fn compte(&mut self, p: &mut Portee, e: &Ex) -> R<u64> {
        let v = self.ex(p, e)?;
        v.libre.or_else(|| self.nombre(v.n)).map_or_else(|| erreur(e.ligne, "Il faut un nombre connu d'avance ici.", ""), Ok)
    }
    fn large(&mut self, p: &mut Portee, e: &Option<Ex>) -> R<Option<u8>> {
        let Some(e) = e else { return Ok(None) };
        match self.compte(p, e)? {
            l @ 1..=64 => Ok(Some(l as u8)),
            l => erreur(e.ligne, "Un fil a de 1 à 64 bits, pas {}.", l),
        }
    }

    fn nom(&mut self, p: &mut Portee, nom: &str, ligne: usize) -> R<Val> {
        let Some(q) = p.noms.get(nom).cloned() else {
            // Un bloc voit les constantes de la puce, rien d'autre.
            let t = self.t;
            for (x, l) in &t.phrases {
                if let Phrase::Const(n, e) = x {
                    if n == nom && !p.prefixe.is_empty() {
                        let v = self.compte(&mut Portee::default(), e).map_err(|e| Erreur { ligne: *l, ..e })?;
                        return Ok(Val { n: 0, l: 0, libre: Some(v) });
                    }
                }
            }
            return erreur(ligne, "Le nom {} n'est pas connu.", nom);
        };
        match q {
            Quoi_::Val(v) => Ok(v),
            Quoi_::EnCours(Some(v)) => Ok(v),
            Quoi_::EnCours(None) => erreur(ligne, "Le fil {} dépend de lui-même : dites sa largeur.", nom),
            Quoi_::Memoire(_) => erreur(ligne, "Il faut une adresse à {}.", nom),
            Quoi_::Attend { e, large, rang, groupe } => {
                self.profond += 1;
                if self.profond > 400 {
                    return erreur(ligne, "Le texte est trop long.", "");
                }
                let promis = large.map(|l| self.val_neuve(l));
                p.noms.insert(nom.into(), Quoi_::EnCours(promis));
                let v = match self.rendus.get(&groupe).filter(|_| groupe != 0) {
                    Some(l) => l[rang],
                    None => {
                        let l = self.plusieurs(p, &e)?;
                        let v = *l.get(rang).ok_or(Erreur { ligne: e.ligne, quoi: "Ce bloc ne rend pas autant de valeurs.", mot: String::new() })?;
                        if groupe != 0 {
                            self.rendus.insert(groupe, l);
                        }
                        v
                    }
                };
                self.profond -= 1;
                let v = match promis {
                    Some(x) => {
                        let n = self.a_la_largeur(e.ligne, v, x.l)?;
                        // Le fil promis a-t-il servi ? Alors il recopie sa valeur ; sinon elle le remplace.
                        if self.p.ops.iter().any(|o| self.p.lus(o).contains(&x.n)) {
                            self.p.ops.push(Op { q: Quoi::Tranche, s: x.n, a: n, b: RIEN, c: RIEN, k: 0 });
                            x
                        } else {
                            self.val(n)
                        }
                    }
                    None => v,
                };
                p.noms.insert(nom.into(), Quoi_::Val(v));
                if v.libre.is_none() {
                    self.p.noms.push((format!("{}{nom}", p.prefixe), v.n));
                }
                Ok(v)
            }
        }
    }
    fn val_neuve(&mut self, l: u8) -> Val {
        Val { n: self.net(l), l, libre: None }
    }

    /// Ce que rend une expression : une valeur, ou les valeurs d'un bloc.
    fn plusieurs(&mut self, p: &mut Portee, e: &Ex) -> R<Vec<Val>> {
        if let E::Appel(nom, args) = &e.e {
            if self.t.blocs.contains_key(nom) {
                return self.bloc(p, nom, args, e.ligne);
            }
        }
        Ok(vec![self.ex(p, e)?])
    }

    fn ex(&mut self, p: &mut Portee, e: &Ex) -> R<Val> {
        let n = e.ligne;
        Ok(match &e.e {
            E::Nombre(v, None) => Val { n: 0, l: 0, libre: Some(*v) },
            E::Nombre(v, Some(l)) => {
                let x = self.fixe(*v, *l);
                self.val(x)
            }
            E::Nom(nom) => self.nom(p, nom, n)?,
            E::Un(s, a) => {
                let a = self.ex(p, a)?;
                if let Some(x) = a.libre {
                    return match *s {
                        "-" => Ok(Val { libre: Some(x.wrapping_neg()), ..a }),
                        "!" => Ok(Val { libre: Some((x == 0) as u64), ..a }),
                        _ => Ok(Val { libre: Some(!x), ..a }),
                    };
                }
                let r = match *s {
                    "~" => self.op(n, Quoi::Non, a.l, a.n, RIEN, RIEN, 0)?,
                    "-" => {
                        let zero = self.fixe(0, a.l);
                        self.op(n, Quoi::Moins, a.l, zero, a.n, RIEN, 0)?
                    }
                    _ => {
                        let b = self.bit(n, a)?;
                        self.op(n, Quoi::Non, 1, b, RIEN, RIEN, 0)?
                    }
                };
                self.val(r)
            }
            E::Deux(s, a, b) => {
                let (a, b) = (self.ex(p, a)?, self.ex(p, b)?);
                if let (Some(x), Some(y)) = (a.libre, b.libre) {
                    let v = match *s {
                        "|" => x | y,
                        "^" => x ^ y,
                        "&" => x & y,
                        "+" => x.wrapping_add(y),
                        "-" => x.wrapping_sub(y),
                        "<<" => x.checked_shl(y as u32).unwrap_or(0),
                        ">>" => x.checked_shr(y as u32).unwrap_or(0),
                        "==" => (x == y) as u64,
                        "!=" => (x != y) as u64,
                        "<" => (x < y) as u64,
                        ">" => (x > y) as u64,
                        "<=" => (x <= y) as u64,
                        ">=" => (x >= y) as u64,
                        "&&" => (x != 0 && y != 0) as u64,
                        _ => (x != 0 || y != 0) as u64,
                    };
                    return Ok(Val { n: 0, l: 0, libre: Some(v) });
                }
                let r = match *s {
                    "&&" | "||" => {
                        let (x, y) = (self.bit(n, a)?, self.bit(n, b)?);
                        self.op(n, if *s == "&&" { Quoi::Et } else { Quoi::Ou }, 1, x, y, RIEN, 0)?
                    }
                    "<<" | ">>" => {
                        let Val { n: x, l, libre: None } = a else { return erreur(n, "Un décalage veut un fil, pas un nombre.", "") };
                        match b.libre.or_else(|| self.nombre(b.n)) {
                            // Un decalage connu d'avance n'est que du fil.
                            Some(k) if k >= l as u64 => self.fixe(0, l),
                            Some(0) => x,
                            Some(k) => {
                                let zero = self.fixe(0, k as u8);
                                if *s == ">>" {
                                    let haut = self.op(n, Quoi::Tranche, l - k as u8, x, RIEN, RIEN, k as u32)?;
                                    self.op(n, Quoi::Colle, l, zero, haut, RIEN, l as u32 - k as u32)?
                                } else {
                                    let bas = self.op(n, Quoi::Tranche, l - k as u8, x, RIEN, RIEN, 0)?;
                                    self.op(n, Quoi::Colle, l, bas, zero, RIEN, k as u32)?
                                }
                            }
                            None => self.op(n, if *s == "<<" { Quoi::Gauche } else { Quoi::Droite }, l, x, b.n, RIEN, 0)?,
                        }
                    }
                    _ => {
                        let (x, y, l) = self.ensemble(n, a, b)?;
                        let non = |f: &mut Self, v: Net| f.op(n, Quoi::Non, 1, v, RIEN, RIEN, 0);
                        match *s {
                            "|" => self.op(n, Quoi::Ou, l, x, y, RIEN, 0)?,
                            "^" => self.op(n, Quoi::Oux, l, x, y, RIEN, 0)?,
                            "&" => self.op(n, Quoi::Et, l, x, y, RIEN, 0)?,
                            "+" => self.op(n, Quoi::Plus, l, x, y, RIEN, 0)?,
                            "-" => self.op(n, Quoi::Moins, l, x, y, RIEN, 0)?,
                            "==" => self.op(n, Quoi::Egal, 1, x, y, RIEN, 0)?,
                            "!=" => {
                                let v = self.op(n, Quoi::Egal, 1, x, y, RIEN, 0)?;
                                non(self, v)?
                            }
                            "<" => self.op(n, Quoi::Petit, 1, x, y, RIEN, 0)?,
                            ">" => self.op(n, Quoi::Petit, 1, y, x, RIEN, 0)?,
                            ">=" => {
                                let v = self.op(n, Quoi::Petit, 1, x, y, RIEN, 0)?;
                                non(self, v)?
                            }
                            _ => {
                                let v = self.op(n, Quoi::Petit, 1, y, x, RIEN, 0)?;
                                non(self, v)?
                            }
                        }
                    }
                };
                self.val(r)
            }
            E::Si(c, a, b) => {
                let c = self.ex(p, c)?;
                let c = self.bit(n, c)?;
                let (a, b) = (self.ex(p, a)?, self.ex(p, b)?);
                let (a, b, l) = self.ensemble(n, a, b)?;
                let r = self.op(n, Quoi::Choix, l, a, b, c, 0)?;
                self.val(r)
            }
            E::Selon(x, cas, sinon) => {
                let x = self.ex(p, x)?;
                if x.libre.is_some() || x.l > 10 {
                    return erreur(n, "« selon » veut un fil de dix bits au plus.", "");
                }
                let mut voies: Vec<Option<Val>> = vec![None; 1 << x.l];
                let mut toutes = Vec::new();
                for (l, e) in cas {
                    let v = self.ex(p, e)?;
                    toutes.push(v);
                    for k in l {
                        let i = self.compte(p, k)?;
                        match voies.get_mut(i as usize) {
                            Some(z @ None) => *z = Some(v),
                            _ => return erreur(k.ligne, "Le cas {} est de trop.", i),
                        }
                    }
                }
                let autre = match sinon {
                    Some(e) => Some(self.ex(p, e)?),
                    None if voies.contains_none() => return erreur(n, "Il manque un « sinon ».", ""),
                    None => None,
                };
                toutes.extend(autre);
                let l = match toutes.iter().filter(|v| v.libre.is_none()).map(|v| v.l).max() {
                    Some(l) => l,
                    None => toutes.iter().map(|v| (64 - v.libre.unwrap().leading_zeros()).max(1) as u8).max().unwrap_or(1),
                };
                let mut table = Vec::with_capacity(voies.len());
                for v in voies {
                    table.push(match v {
                        Some(v) => self.a_la_largeur(n, v, l)?,
                        None => RIEN,
                    });
                }
                let autre = match autre {
                    Some(v) => self.a_la_largeur(n, v, l)?,
                    None => table[0],
                };
                let k = match self.p.tables.iter().position(|t| *t == table) {
                    Some(k) => k,
                    None => {
                        self.p.tables.push(table);
                        self.p.tables.len() - 1
                    }
                };
                let r = self.op(n, Quoi::Selon, l, x.n, autre, RIEN, k as u32)?;
                self.val(r)
            }
            E::Tranche(x, haut, bas) => {
                let x = self.ex(p, x)?;
                let (haut, bas) = (self.compte(p, haut)?, self.compte(p, bas)?);
                if x.libre.is_some() || haut < bas || haut >= x.l as u64 {
                    return erreur(n, "Les bits {} n'y sont pas.", format!("{haut}..{bas}"));
                }
                let r = self.op(n, Quoi::Tranche, (haut - bas + 1) as u8, x.n, RIEN, RIEN, bas as u32)?;
                self.val(r)
            }
            E::Index(x, i) => {
                // Un mot d'une memoire, ou un bit d'un fil.
                if let E::Nom(nom) = &x.e {
                    if let Some(Quoi_::Memoire(k)) = p.noms.get(nom) {
                        let k = *k;
                        let i = self.ex(p, i)?;
                        let (mots, l) = (self.p.memoires[k].mots, self.p.memoires[k].largeur);
                        let large = (32 - (mots - 1).leading_zeros()).max(1) as u8;
                        let a = if i.libre.is_none() && i.l > large { self.op(n, Quoi::Tranche, large, i.n, RIEN, RIEN, 0)? } else { self.a_la_largeur(n, i, large)? };
                        let avant = self.p.ops.len();
                        let r = self.op(n, Quoi::Lit, l, a, RIEN, RIEN, k as u32)?;
                        self.p.memoires[k].lectures += (self.p.ops.len() > avant) as u32;
                        return Ok(self.val(r));
                    }
                }
                let (x, i) = (self.ex(p, x)?, self.ex(p, i)?);
                if x.libre.is_some() {
                    return erreur(n, "Les bits {} n'y sont pas.", "");
                }
                let r = match i.libre.or_else(|| self.nombre(i.n)) {
                    Some(k) if k >= x.l as u64 => return erreur(n, "Les bits {} n'y sont pas.", k),
                    Some(k) => self.op(n, Quoi::Tranche, 1, x.n, RIEN, RIEN, k as u32)?,
                    None => {
                        let d = self.op(n, Quoi::Droite, x.l, x.n, i.n, RIEN, 0)?;
                        self.op(n, Quoi::Tranche, 1, d, RIEN, RIEN, 0)?
                    }
                };
                self.val(r)
            }
            E::Colle(l) => {
                let mut tout: Option<Val> = None;
                for x in l {
                    let v = self.ex(p, x)?;
                    if v.libre.is_some() {
                        return erreur(x.ligne, "Ce nombre doit dire sa largeur : 0b0, 0x00.", "");
                    }
                    tout = Some(match tout {
                        None => v,
                        Some(a) if a.l as usize + v.l as usize > 64 => return erreur(n, "Un fil a de 1 à 64 bits, pas {}.", a.l as usize + v.l as usize),
                        Some(a) => {
                            let r = self.op(n, Quoi::Colle, a.l + v.l, a.n, v.n, RIEN, v.l as u32)?;
                            self.val(r)
                        }
                    });
                }
                tout.unwrap()
            }
            E::Appel(nom, args) => {
                let q = match nu(nom).as_str() {
                    "repete" => {
                        let [k, x] = &args[..] else { return erreur(n, "{} : il n'y a pas le bon nombre de valeurs.", nom) };
                        let (k, x) = (self.compte(p, k)?, self.ex(p, x)?);
                        let b = self.bit(n, x)?;
                        if !(1..=64).contains(&k) {
                            return erreur(n, "Un fil a de 1 à 64 bits, pas {}.", k);
                        }
                        let r = self.op(n, Quoi::Repete, k as u8, b, RIEN, RIEN, 0)?;
                        return Ok(self.val(r));
                    }
                    // Un nombre signe, amene a une plus grande largeur.
                    "signe" => {
                        let [k, x] = &args[..] else { return erreur(n, "{} : il n'y a pas le bon nombre de valeurs.", nom) };
                        let (k, x) = (self.compte(p, k)?, self.ex(p, x)?);
                        if x.libre.is_some() || k > 64 || k < x.l as u64 {
                            return erreur(n, "Un fil a de 1 à 64 bits, pas {}.", k);
                        }
                        if k == x.l as u64 {
                            return Ok(x);
                        }
                        let s = self.op(n, Quoi::Tranche, 1, x.n, RIEN, RIEN, x.l as u32 - 1)?;
                        let h = self.op(n, Quoi::Repete, k as u8 - x.l, s, RIEN, RIEN, 0)?;
                        let r = self.op(n, Quoi::Colle, k as u8, h, x.n, RIEN, x.l as u32)?;
                        return Ok(self.val(r));
                    }
                    "somme" => {
                        // a + b + une retenue, et le bit de plus.
                        let [a, b, c] = &args[..] else { return erreur(n, "{} : il n'y a pas le bon nombre de valeurs.", nom) };
                        let (a, b, c) = (self.ex(p, a)?, self.ex(p, b)?, self.ex(p, c)?);
                        let c = self.bit(n, c)?;
                        let (a, b, l) = self.ensemble(n, a, b)?;
                        if l == 64 {
                            return erreur(n, "Un fil a de 1 à 64 bits, pas {}.", 65);
                        }
                        let (a, b) = (self.val(a), self.val(b));
                        let (a, b) = (self.a_la_largeur(n, a, l + 1)?, self.a_la_largeur(n, b, l + 1)?);
                        let r = self.op(n, Quoi::Plus, l + 1, a, b, c, 0)?;
                        return Ok(self.val(r));
                    }
                    "petit" => {
                        let [a, b] = &args[..] else { return erreur(n, "{} : il n'y a pas le bon nombre de valeurs.", nom) };
                        let (a, b) = (self.ex(p, a)?, self.ex(p, b)?);
                        let (a, b, _) = self.ensemble(n, a, b)?;
                        let r = self.op(n, Quoi::PetitS, 1, a, b, RIEN, 0)?;
                        return Ok(self.val(r));
                    }
                    "un" => Quoi::Un,
                    "tous" => Quoi::Tous,
                    "impair" => Quoi::Impair,
                    _ if self.t.blocs.contains_key(nom) => {
                        let l = self.bloc(p, nom, args, n)?;
                        return Ok(l[0]);
                    }
                    _ => return erreur(n, "Le nom {} n'est pas connu.", nom),
                };
                let [x] = &args[..] else { return erreur(n, "{} : il n'y a pas le bon nombre de valeurs.", nom) };
                let x = self.ex(p, x)?;
                if x.libre.is_some() {
                    return erreur(n, "Ce nombre doit dire sa largeur : 0b0, 0x00.", "");
                }
                let r = self.op(n, q, 1, x.n, RIEN, RIEN, 0)?;
                self.val(r)
            }
        })
    }

    fn bloc(&mut self, p: &mut Portee, nom: &str, args: &[Ex], ligne: usize) -> R<Vec<Val>> {
        let t = self.t;
        let b = &t.blocs[nom];
        self.profond += 1;
        if self.profond > 200 {
            return erreur(ligne, "Le bloc {} se contient lui-même.", nom);
        }
        if args.len() != b.recoit.len() {
            return erreur(ligne, "{} : il n'y a pas le bon nombre de valeurs.", nom);
        }
        self.suivant += 1;
        let mut q = Portee { noms: HashMap::new(), prefixe: format!("{}{nom}{}.", p.prefixe, self.suivant) };
        for (d, a) in b.recoit.iter().zip(args) {
            let l = self.large(&mut q, &d.large)?.unwrap_or(1);
            let v = self.ex(p, a)?;
            let n = self.a_la_largeur(a.ligne, v, l)?;
            q.noms.insert(d.nom.clone(), Quoi_::Val(self.val(n)));
        }
        let mut sorties = Vec::new();
        for d in &b.rend {
            sorties.push((d.nom.clone(), self.large(&mut q, &d.large)?.unwrap_or(1)));
        }
        self.corps(&mut q, &b.corps, &sorties)?;
        let mut l = Vec::new();
        for (nom, _) in &sorties {
            l.push(self.nom(&mut q, nom, ligne)?);
        }
        self.profond -= 1;
        Ok(l)
    }

    fn neuf(&self, p: &Portee, nom: &str, ligne: usize) -> R<()> {
        if p.noms.contains_key(nom) { erreur(ligne, "Le nom {} sert déjà.", nom) } else { Ok(()) }
    }

    /// Lit toutes les phrases d'une portee. `sorties` : ce que rend un bloc, et qu'une phrase `nom = ...` y definit.
    fn corps(&mut self, p: &mut Portee, l: &[(Phrase, usize)], sorties: &[(String, u8)]) -> R<()> {
        // D'abord ce qui a un nom et une largeur ; puis ce qui s'en sert.
        let mut larges: HashMap<String, u8> = sorties.iter().cloned().collect();
        let mut fils: Vec<(Phrase, usize)> = Vec::new();
        for (x, n) in l {
            let n = *n;
            match x {
                Phrase::Const(nom, e) => {
                    self.neuf(p, nom, n)?;
                    let v = self.compte(p, e)?;
                    p.noms.insert(nom.clone(), Quoi_::Val(Val { n: 0, l: 0, libre: Some(v) }));
                }
                Phrase::Registre(d, _) => {
                    for d in d {
                        self.neuf(p, &d.nom, n)?;
                        let l = self.large(p, &d.large)?.unwrap_or(1);
                        let q = self.net(l);
                        let nom = format!("{}{}", p.prefixe, d.nom);
                        self.p.noms.push((nom.clone(), q));
                        self.p.registres.push(Registre { nom, q, d: RIEN, si: RIEN, horloge: RIEN });
                        p.noms.insert(d.nom.clone(), Quoi_::Val(self.val(q)));
                    }
                }
                Phrase::Memoire { nom, genre, mots, large, par, contenu, programme, .. } => {
                    self.neuf(p, nom, n)?;
                    let (mots, l) = (self.compte(p, mots)?, self.compte(p, large)?);
                    if mots == 0 || mots > MOTS_MAX || !(1..=64).contains(&l) {
                        return erreur(n, "Cette mémoire n'est pas possible : {}.", format!("{mots} × {l}"));
                    }
                    let genre = match genre {
                        Genre::Ecran { .. } => Genre::Ecran { par: match par {
                            Some(e) => self.compte(p, e)?.clamp(1, mots) as u32,
                            None => 1,
                        } },
                        g => *g,
                    };
                    let mut dedans = Vec::new();
                    for e in contenu.iter().flatten() {
                        let v = self.compte(p, e)?;
                        dedans.push(v & masque_de(l as u8));
                    }
                    if *programme {
                        dedans = self.programme.iter().map(|v| v & masque_de(l as u8)).collect();
                    }
                    if dedans.len() as u64 > mots {
                        return erreur(n, "Le programme a {} : il ne tient pas.", format!("{} / {mots}", dedans.len()));
                    }
                    self.p.memoires.push(Memoire { nom: format!("{}{nom}", p.prefixe), genre, mots: mots as u32, largeur: l as u8, horloge: RIEN, ecrit: Vec::new(), lectures: 0, contenu: dedans });
                    p.noms.insert(nom.clone(), Quoi_::Memoire(self.p.memoires.len() - 1));
                }
                Phrase::Touches { nom, n: k, par, noms } => {
                    self.neuf(p, nom, n)?;
                    let k = self.compte(p, k)?;
                    if !(1..=64).contains(&k) {
                        return erreur(n, "Un fil a de 1 à 64 bits, pas {}.", k);
                    }
                    let par = match par {
                        Some(e) => self.compte(p, e)?.clamp(1, k) as u32,
                        None => k.min(16) as u32,
                    };
                    // Des espaces separent les noms ; sinon, une touche par signe.
                    let mots: Vec<String> = if noms.contains(' ') { noms.split_whitespace().map(|x| x.to_string()).collect() } else { noms.chars().map(|c| c.to_string()).collect() };
                    let net = self.net(k as u8);
                    self.p.noms.push((nom.clone(), net));
                    self.p.touches.push(Touches { nom: nom.clone(), net, noms: (0..k as usize).map(|i| mots.get(i).cloned().unwrap_or_default()).collect(), par });
                    p.noms.insert(nom.clone(), Quoi_::Val(self.val(net)));
                }
                Phrase::Bat(nom, f) => {
                    self.neuf(p, nom, n)?;
                    if !(1.0..=5e9).contains(f) {
                        return erreur(n, "Il faut un nombre connu d'avance ici.", "");
                    }
                    let net = self.net(1);
                    self.p.noms.push((nom.clone(), net));
                    self.p.oscillateurs.push((net, *f));
                    p.noms.insert(nom.clone(), Quoi_::Val(self.val(net)));
                }
                Phrase::Eveil(nom) => {
                    self.neuf(p, nom, n)?;
                    let net = self.net(1);
                    self.p.noms.push((nom.clone(), net));
                    self.p.eveils.push(net);
                    p.noms.insert(nom.clone(), Quoi_::Val(self.val(net)));
                }
                Phrase::Fil(d, e) => {
                    self.suivant += 1;
                    for (rang, x) in d.iter().enumerate() {
                        self.neuf(p, &x.nom, n)?;
                        let large = self.large(p, &x.large)?;
                        match e {
                            Some(e) => {
                                p.noms.insert(x.nom.clone(), Quoi_::Attend { e: e.clone(), large, rang, groupe: if d.len() > 1 { self.suivant } else { 0 } });
                            }
                            None => {
                                larges.insert(x.nom.clone(), large.unwrap_or(1));
                            }
                        }
                    }
                    fils.push((x.clone(), n));
                }
                Phrase::Plus(_) | Phrase::Moins(_) | Phrase::Port(..) if !p.prefixe.is_empty() => return erreur(n, "Un bloc n'a pas de broches.", ""),
                _ => {}
            }
        }
        // `nom = valeur` : un fil annonce, une sortie d'un bloc.
        for (x, n) in l {
            if let Phrase::Vaut(nom, e, None) = x {
                if let Some(large) = larges.get(nom) {
                    self.neuf(p, nom, *n)?;
                    p.noms.insert(nom.clone(), Quoi_::Attend { e: e.clone(), large: Some(*large), rang: 0, groupe: 0 });
                    fils.push((x.clone(), *n));
                    continue;
                }
                if !p.prefixe.is_empty() {
                    return erreur(*n, "Le nom {} n'est pas connu.", nom);
                }
            }
        }
        for nom in larges.keys() {
            if !p.noms.contains_key(nom) {
                return erreur(l.first().map_or(1, |x| x.1), "Le fil {} n'a pas de valeur.", nom);
            }
        }
        for (x, n) in &fils {
            match x {
                Phrase::Fil(d, Some(_)) => {
                    for d in d {
                        self.nom(p, &d.nom, *n)?;
                    }
                }
                Phrase::Vaut(nom, ..) => {
                    self.nom(p, nom, *n)?;
                }
                _ => {}
            }
        }
        // Les horloges, puis ce que chacun retient.
        for (x, n) in l {
            match x {
                Phrase::Registre(d, h) => {
                    let v = self.ex(p, h)?;
                    let h = self.bit(*n, v)?;
                    for d in d {
                        let nom = format!("{}{}", p.prefixe, d.nom);
                        self.p.registres.iter_mut().find(|r| r.nom == nom).unwrap().horloge = h;
                    }
                }
                Phrase::Memoire { nom, horloge: Some(h), .. } => {
                    let v = self.ex(p, h)?;
                    let h = self.bit(*n, v)?;
                    let Some(Quoi_::Memoire(k)) = p.noms.get(nom) else { unreachable!() };
                    self.p.memoires[*k].horloge = h;
                }
                _ => {}
            }
        }
        for (x, n) in l {
            let n = *n;
            let Phrase::Retient(nom, adresse, e, si) = x else { continue };
            let si = match si {
                Some(c) => {
                    let v = self.ex(p, c)?;
                    self.bit(n, v)?
                }
                None => RIEN,
            };
            match (p.noms.get(nom).cloned(), adresse) {
                (Some(Quoi_::Memoire(k)), Some(a)) => {
                    if self.p.memoires[k].genre == Genre::Morte {
                        return erreur(n, "On n'écrit pas dans la mémoire morte {}.", nom);
                    }
                    let (mots, l) = (self.p.memoires[k].mots, self.p.memoires[k].largeur);
                    let large = (32 - (mots - 1).leading_zeros()).max(1) as u8;
                    let a = self.ex(p, a)?;
                    let a = if a.libre.is_none() && a.l > large { self.op(n, Quoi::Tranche, large, a.n, RIEN, RIEN, 0)? } else { self.a_la_largeur(n, a, large)? };
                    let v = self.ex(p, e)?;
                    let v = self.a_la_largeur(n, v, l)?;
                    self.p.memoires[k].ecrit.push([a, v, si]);
                }
                (_, None) => {
                    let nom_ = format!("{}{nom}", p.prefixe);
                    let Some(k) = self.p.registres.iter().position(|r| r.nom == nom_) else { return erreur(n, "{} n'est pas un registre.", nom) };
                    let v = self.ex(p, e)?;
                    let l = self.p.largeurs[self.p.registres[k].q as usize];
                    let v = self.a_la_largeur(n, v, l)?;
                    let (d, avant) = (self.p.registres[k].d, self.p.registres[k].si);
                    // La derniere phrase dont la condition est vraie l'emporte.
                    let (d, s) = if d == RIEN || si == RIEN {
                        (v, si)
                    } else {
                        (self.op(n, Quoi::Choix, l, v, d, si, 0)?, if avant == RIEN { RIEN } else { self.op(n, Quoi::Ou, 1, avant, si, RIEN, 0)? })
                    };
                    (self.p.registres[k].d, self.p.registres[k].si) = (d, s);
                }
                _ => return erreur(n, "{} n'est pas un registre.", nom),
            }
        }
        Ok(())
    }

    /// Toute la puce : ses broches, son corps, ce qui en sort.
    fn tout(&mut self) -> R<()> {
        let t = self.t;
        let mut p = Portee::default();
        for (x, n) in &t.phrases {
            if let Phrase::Const(nom, e) = x {
                self.neuf(&p, nom, *n)?;
                let v = self.compte(&mut p, e)?;
                p.noms.insert(nom.clone(), Quoi_::Val(Val { n: 0, l: 0, libre: Some(v) }));
            }
        }
        let (mut suivante, mut prises) = (1u64, BTreeMap::new());
        for (x, n) in &t.phrases {
            let n = *n;
            let mut prend = |f: &mut Self, p: &mut Portee, e: &Option<Ex>, l: u8| -> R<Vec<u16>> {
                if let Some(e) = e {
                    suivante = f.compte(p, e)?;
                }
                let v: Vec<u16> = (suivante..suivante + l as u64).map(|b| b.min(9999) as u16).collect();
                suivante += l as u64;
                for b in &v {
                    if *b == 0 || *b > 512 || prises.insert(*b, ()).is_some() {
                        return erreur(n, "La broche {} sert déjà, ou n'existe pas.", b);
                    }
                }
                Ok(v)
            };
            match x {
                Phrase::Plus(l) | Phrase::Moins(l) => {
                    for e in l {
                        let b = prend(self, &mut p, &Some(e.clone()), 1)?;
                        if matches!(x, Phrase::Plus(_)) { self.p.plus.extend(b) } else { self.p.moins.extend(b) }
                    }
                }
                Phrase::Port(sens, d) => {
                    for d in d {
                        self.neuf(&p, &d.nom, n)?;
                        let l = self.large(&mut p, &d.large)?.unwrap_or(1);
                        let broches = prend(self, &mut p, &d.broche, l)?;
                        let entree = if *sens == Sens::Sortie { RIEN } else { self.net(l) };
                        if entree != RIEN {
                            self.p.noms.push((d.nom.clone(), entree));
                            p.noms.insert(d.nom.clone(), Quoi_::Val(self.val(entree)));
                        }
                        self.p.ports.push(Port { nom: d.nom.clone(), largeur: l, broches, entree, sorties: Vec::new(), ohms: d.ohms });
                    }
                }
                _ => {}
            }
        }
        // Une sortie sans condition se lit comme un fil.
        let mut sorties = Vec::new();
        for (x, n) in &t.phrases {
            if let Phrase::Vaut(nom, _, None) = x {
                if let Some(q) = self.p.ports.iter().find(|q| q.nom == *nom && q.entree == RIEN) {
                    if sorties.iter().any(|(s, _): &(String, u8)| s == nom) {
                        return erreur(*n, "Le nom {} sert déjà.", nom);
                    }
                    sorties.push((nom.clone(), q.largeur));
                }
            }
        }
        let reste: Vec<(Phrase, usize)> = t.phrases.iter().filter(|x| !matches!(x.0, Phrase::Const(..))).cloned().collect();
        self.corps(&mut p, &reste, &sorties)?;
        for (x, n) in &t.phrases {
            let Phrase::Vaut(nom, e, si) = x else { continue };
            let Some(k) = self.p.ports.iter().position(|q| q.nom == *nom) else {
                if si.is_some() || !p.noms.contains_key(nom) {
                    return erreur(*n, "Le nom {} n'est pas connu.", nom);
                }
                continue;
            };
            let v = if sorties.iter().any(|s| s.0 == *nom) && si.is_none() { self.nom(&mut p, nom, *n)? } else { self.ex(&mut p, e)? };
            let v = self.a_la_largeur(*n, v, self.p.ports[k].largeur)?;
            let si = match si {
                Some(c) => {
                    let c = self.ex(&mut p, c)?;
                    self.bit(*n, c)?
                }
                None => RIEN,
            };
            self.p.ports[k].sorties.push((v, si));
        }
        for q in &self.p.ports {
            if q.entree == RIEN && q.sorties.is_empty() {
                return erreur(1, "Le fil {} n'a pas de valeur.", &q.nom);
            }
        }
        if self.p.plus.is_empty() || self.p.moins.is_empty() {
            return erreur(1, "La puce n'est pas alimentée : dites « plus @ 1 » et « moins @ 2 ».", "");
        }
        // Un registre que rien n'ecrit garde ce que le hasard lui a donne.
        for r in &mut self.p.registres {
            if r.d == RIEN {
                (r.d, r.si) = (r.q, RIEN);
            }
        }
        Ok(())
    }
}

trait Manque {
    fn contains_none(&self) -> bool;
}
impl Manque for Vec<Option<Val>> {
    fn contains_none(&self) -> bool {
        self.iter().any(|v| v.is_none())
    }
}

/// Retire ce qui ne sert a rien, et range les operations dans l'ordre ou elles se lisent.
fn ranger(p: &mut Puce) {
    let mut fait_par: HashMap<Net, usize> = p.ops.iter().enumerate().map(|(k, o)| (o.s, k)).collect();
    let mut file: Vec<Net> = p.ports.iter().flat_map(|q| q.sorties.iter().flat_map(|s| [s.0, s.1])).collect();
    file.extend(p.registres.iter().flat_map(|r| [r.d, r.si, r.horloge]));
    file.extend(p.memoires.iter().flat_map(|m| m.ecrit.iter().flatten().copied().chain([m.horloge])));
    let mut garde = vec![false; p.ops.len()];
    while let Some(n) = file.pop() {
        if let Some(k) = fait_par.remove(&n) {
            garde[k] = true;
            let o = p.ops[k];
            file.extend(p.lus(&o));
        }
    }
    let ops: Vec<Op> = p.ops.iter().zip(&garde).filter(|x| *x.1).map(|x| *x.0).collect();
    // L'ordre : une operation apres celles dont elle lit le resultat. Ce qui tourne en rond vient a la fin.
    let rang: HashMap<Net, usize> = ops.iter().enumerate().map(|(k, o)| (o.s, k)).collect();
    let mut attend: Vec<usize> = ops.iter().map(|o| p.lus(o).iter().filter(|n| rang.contains_key(n)).count()).collect();
    let mut suivants: Vec<Vec<usize>> = vec![Vec::new(); ops.len()];
    for (k, o) in ops.iter().enumerate() {
        for n in p.lus(o) {
            if let Some(j) = rang.get(&n) {
                suivants[*j].push(k);
            }
        }
    }
    let mut pret: Vec<usize> = (0..ops.len()).filter(|k| attend[*k] == 0).collect();
    let mut ordre = Vec::with_capacity(ops.len());
    let mut mis = vec![false; ops.len()];
    let mut i = 0;
    while ordre.len() < ops.len() {
        if i == pret.len() {
            // Une boucle : on en ouvre une, la premiere du texte.
            let k = (0..ops.len()).find(|k| !mis[*k] && attend[*k] > 0).unwrap();
            attend[k] = 0;
            pret.push(k);
        }
        let k = pret[i];
        i += 1;
        if std::mem::replace(&mut mis[k], true) {
            continue;
        }
        ordre.push(ops[k]);
        for j in &suivants[k] {
            if attend[*j] > 0 {
                attend[*j] -= 1;
                if attend[*j] == 0 && !mis[*j] {
                    pret.push(*j);
                }
            }
        }
    }
    p.ops = ordre;
}

/// Lit le dessin d'une puce. `programme` : ce que tient une `rom ... = programme`.
pub fn lire(texte: &str, programme: &[u64]) -> R<Puce> {
    let mut l = Lecteur { l: mots(texte)?, i: 0 };
    let t = l.texte()?;
    if t.phrases.is_empty() {
        return erreur(1, "Le dessin est vide.", "");
    }
    let mut f = Fait { p: Puce { nom: t.nom.clone(), ..Puce::default() }, t: &t, deja: HashMap::new(), rendus: HashMap::new(), suivant: 0, profond: 0, programme };
    f.tout()?;
    let mut p = f.p;
    ranger(&mut p);
    Ok(p)
}

/// Le dessin veut-il un programme ?
pub fn veut_programme(texte: &str) -> bool {
    mots(texte).is_ok_and(|l| l.windows(2).any(|w| w[0].0 == Mot::Signe("=") && matches!(&w[1].0, Mot::Nom(x) if nu(x) == "programme")))
}
