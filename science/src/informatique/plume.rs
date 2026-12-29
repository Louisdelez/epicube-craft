//! Plume : un petit langage, traduit en instructions. Tout y est un mot de seize bits : un nombre, une lettre, une adresse. Rien n'y
//! est magique : chaque phrase devient quelques instructions du processeur, que l'on peut lire.
//!
//! ```text
//! const ECRAN = 0x8000
//! var compte = 0
//! var tampon[64]
//! table carres = 0, 1, 4, 9, 16
//! fonction ajoute(a, b) { retourne a + b }
//! fonction debut() {
//!   pour i de 0 à 4 { compte = ajoute(compte, carres[i]) }
//!   si compte > 20 { mem[ECRAN] = compte } sinon { compte += 1 }
//! }
//! ```
use super::assembleur::{code, traduire as assembler, Jeu, Objet};
use super::masque::{erreur, mots, nu, Erreur, Lecteur, Mot};
use std::collections::HashMap;
use std::fmt::Write;

type R<T> = Result<T, Erreur>;

/// Ou se rangent les variables simples (tout en haut : une instruction courte les atteint), les tableaux, et la pile.
const HAUT: u16 = 0xFF80;
const HAUTS: usize = 120;
const TABLEAUX: u16 = 0x2000;
const PILE: u16 = 0x3F80;

#[derive(Clone, Debug)]
enum E {
    Nombre(u16),
    /// Une adresse que l'assembleur connaitra, et ce qu'on y ajoute.
    Adresse(String, u16),
    Nom(String),
    Un(&'static str, Box<Ex>),
    Deux(&'static str, Box<Ex>, Box<Ex>),
    Index(Box<Ex>, Box<Ex>),
    Appel(String, Vec<Ex>),
    /// Une variable d'une fonction, une fois trouvee.
    Local(usize),
    /// Une variable de tout le programme : son adresse.
    Global(u16),
}
#[derive(Clone, Debug)]
struct Ex {
    e: E,
    ligne: usize,
}

#[derive(Clone, Debug)]
enum P {
    Var(Vec<(String, Option<Ex>)>),
    /// La cible, ce qu'on y met.
    Met(Ex, Ex),
    Seule(Ex),
    Si(Ex, Vec<Ph>, Vec<Ph>),
    /// La condition, le corps, et ce qui se fait a la fin de chaque tour.
    Tant(Ex, Vec<Ph>, Vec<Ph>),
    Retourne(Option<Ex>),
    Sors,
    Continue,
    Bloc(Vec<Ph>),
}
type Ph = (P, usize);

struct Fonction {
    args: Vec<String>,
    corps: Vec<Ph>,
    ligne: usize,
}

enum Nom {
    Const(u16),
    Global(u16),
    /// L'adresse de son premier mot.
    Tableau(u16),
    Table,
}

// ---- Lire ----

impl Lecteur {
    fn p_ex(&mut self, rang: usize) -> R<Ex> {
        const RANGS: [&[&str]; 9] = [&["||"], &["&&"], &["|"], &["^"], &["&"], &["==", "!="], &["<=", ">=", "<", ">"], &["<<", ">>"], &["+", "-"]];
        if self.i > 4_000_000 {
            return erreur(self.ligne(), "Le texte est trop long.", "");
        }
        if rang < RANGS.len() {
            let mut a = self.p_ex(rang + 1)?;
            loop {
                let ligne = self.ligne();
                let Some(s) = RANGS[rang].iter().copied().find(|s| self.si(s)) else { return Ok(a) };
                a = Ex { e: E::Deux(s, Box::new(a), Box::new(self.p_ex(rang + 1)?)), ligne };
            }
        }
        if rang == RANGS.len() {
            let mut a = self.p_ex(rang + 1)?;
            loop {
                let ligne = self.ligne();
                let Some(s) = ["*", "/", "%"].into_iter().find(|s| self.si(s)) else { return Ok(a) };
                a = Ex { e: E::Deux(s, Box::new(a), Box::new(self.p_ex(rang + 1)?)), ligne };
            }
        }
        let ligne = self.ligne();
        if let Some(s) = ["-", "!", "~"].into_iter().find(|s| self.si(s)) {
            return Ok(Ex { e: E::Un(s, Box::new(self.p_ex(rang)?)), ligne });
        }
        let mut x = match self.prend() {
            Mot::Nombre(v, _) if v <= 0xFFFF => Ex { e: E::Nombre(v as u16), ligne },
            Mot::Nombre(v, _) => return erreur(ligne, "Le nombre {} ne tient pas dans ce fil.", v),
            Mot::Texte(t) => Ex { e: E::Adresse(format!("\"{t}"), 0), ligne },
            Mot::Signe("(") => {
                let x = self.p_ex(0)?;
                self.veut(")")?;
                x
            }
            Mot::Nom(n) if self.si("(") => {
                let mut l = Vec::new();
                while !self.si(")") {
                    l.push(self.p_ex(0)?);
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
            let i = self.p_ex(0)?;
            self.veut("]")?;
            x = Ex { e: E::Index(Box::new(x), Box::new(i)), ligne };
        }
        Ok(x)
    }
    fn p_bloc(&mut self) -> R<Vec<Ph>> {
        let ligne = self.ligne();
        self.veut("{")?;
        let mut l = Vec::new();
        loop {
            self.sauter_fins();
            if self.si("}") {
                return Ok(l);
            }
            if self.fini() {
                return erreur(ligne, "Il manque « {} ».", "}");
            }
            let n = self.ligne();
            l.push((self.p_phrase()?, n));
        }
    }
    fn p_phrase(&mut self) -> R<P> {
        let ligne = self.ligne();
        if matches!(self.voit(), Mot::Signe("{")) {
            return Ok(P::Bloc(self.p_bloc()?));
        }
        if self.si_mot("var") {
            let mut l = Vec::new();
            loop {
                let n = self.nom()?;
                l.push((n, if self.si("=") { Some(self.p_ex(0)?) } else { None }));
                if !self.si(",") {
                    break;
                }
            }
            self.fin()?;
            return Ok(P::Var(l));
        }
        if self.si_mot("si") {
            let c = self.p_ex(0)?;
            let a = self.p_bloc()?;
            let garde = self.i;
            self.sauter_fins();
            let b = if self.si_mot("sinon") {
                if matches!(self.voit(), Mot::Nom(x) if nu(x) == "si") { vec![(self.p_phrase()?, ligne)] } else { self.p_bloc()? }
            } else {
                self.i = garde;
                Vec::new()
            };
            return Ok(P::Si(c, a, b));
        }
        if self.si_mot("tant") {
            if !self.si_mot("que") {
                return erreur(ligne, "Il manque « {} ».", "que");
            }
            let c = self.p_ex(0)?;
            return Ok(P::Tant(c, self.p_bloc()?, Vec::new()));
        }
        if self.si_mot("boucle") {
            return Ok(P::Tant(Ex { e: E::Nombre(1), ligne }, self.p_bloc()?, Vec::new()));
        }
        if self.si_mot("pour") {
            // pour i de a à b : de a jusqu'a b compris ; `pas -1` pour descendre.
            let n = self.nom()?;
            if !self.si_mot("de") {
                return erreur(ligne, "Il manque « {} ».", "de");
            }
            let a = self.p_ex(0)?;
            if !self.si_mot("a") {
                return erreur(ligne, "Il manque « {} ».", "à");
            }
            let b = self.p_ex(0)?;
            let pas = if self.si_mot("pas") { self.p_ex(0)? } else { Ex { e: E::Nombre(1), ligne } };
            let monte = !matches!(&pas.e, E::Un("-", _));
            let corps = self.p_bloc()?;
            let i = Ex { e: E::Nom(n.clone()), ligne };
            let c = Ex { e: E::Deux(if monte { "<=" } else { ">=" }, Box::new(i.clone()), Box::new(b)), ligne };
            let suite = vec![(P::Met(i.clone(), Ex { e: E::Deux("+", Box::new(i), Box::new(pas)), ligne }), ligne)];
            return Ok(P::Bloc(vec![(P::Var(vec![(n, Some(a))]), ligne), (P::Tant(c, corps, suite), ligne)]));
        }
        if self.si_mot("retourne") {
            let v = if matches!(self.voit(), Mot::Fin | Mot::Signe("}" | ";")) { None } else { Some(self.p_ex(0)?) };
            self.fin()?;
            return Ok(P::Retourne(v));
        }
        if self.si_mot("sors") {
            self.fin()?;
            return Ok(P::Sors);
        }
        if self.si_mot("continue") {
            self.fin()?;
            return Ok(P::Continue);
        }
        let x = self.p_ex(0)?;
        let p = if self.si("=") {
            P::Met(x, self.p_ex(0)?)
        } else if let Some(s) = ["+=", "-=", "*=", "|=", "&=", "^=", "<<=", ">>="].into_iter().find(|s| self.si(s)) {
            P::Met(x.clone(), Ex { e: E::Deux(&s[..s.len() - 1], Box::new(x), Box::new(self.p_ex(0)?)), ligne })
        } else {
            P::Seule(x)
        };
        self.fin()?;
        Ok(p)
    }
}

// ---- Ce que tout le programme partage ----

#[derive(Default)]
struct Programme {
    noms: HashMap<String, Nom>,
    fonctions: HashMap<String, Fonction>,
    /// Ce qui se met dans les variables au depart.
    debuts: Vec<(u16, Ex)>,
    /// Les tables, telles que l'assembleur les lira.
    donnees: String,
    textes: Vec<String>,
    hauts: usize,
    tableaux: u16,
}

fn deux(s: &str, a: u16, b: u16) -> Option<u16> {
    let (sa, sb) = (a as i16, b as i16);
    Some(match s {
        "+" => a.wrapping_add(b),
        "-" => a.wrapping_sub(b),
        "*" => a.wrapping_mul(b),
        "/" => if b == 0 { return None } else { sa.wrapping_div(sb) as u16 },
        "%" => if b == 0 { return None } else { sa.wrapping_rem(sb) as u16 },
        "&" => a & b,
        "|" => a | b,
        "^" => a ^ b,
        "<<" => if b > 15 { 0 } else { a << b },
        ">>" => if b > 15 { 0 } else { a >> b },
        "==" => (a == b) as u16,
        "!=" => (a != b) as u16,
        "<" => (sa < sb) as u16,
        ">" => (sa > sb) as u16,
        "<=" => (sa <= sb) as u16,
        ">=" => (sa >= sb) as u16,
        "&&" => (a != 0 && b != 0) as u16,
        _ => (a != 0 || b != 0) as u16,
    })
}

impl Programme {
    fn lire(texte: &str) -> R<Programme> {
        let mut l = Lecteur { l: mots(texte)?, i: 0 };
        let mut p = Programme { tableaux: TABLEAUX, ..Default::default() };
        loop {
            l.sauter_fins();
            if l.fini() {
                return Ok(p);
            }
            let ligne = l.ligne();
            if l.si_mot("const") {
                let n = l.nom()?;
                l.veut("=")?;
                let e = l.p_ex(0)?;
                let v = p.compte(&e)?;
                p.neuf(&n, Nom::Const(v), ligne)?;
                l.fin()?;
            } else if l.si_mot("var") {
                loop {
                    let n = l.nom()?;
                    if l.si("[") {
                        let e = l.p_ex(0)?;
                        let k = p.compte(&e)?;
                        l.veut("]")?;
                        if k == 0 || p.tableaux as u32 + k as u32 > PILE as u32 - 256 {
                            return erreur(ligne, "Il n'y a plus de place en mémoire vive pour {}.", n);
                        }
                        p.neuf(&n, Nom::Tableau(p.tableaux), ligne)?;
                        p.tableaux += k;
                    } else {
                        if p.hauts == HAUTS {
                            return erreur(ligne, "Il n'y a plus de place en mémoire vive pour {}.", n);
                        }
                        let a = HAUT + p.hauts as u16;
                        p.hauts += 1;
                        p.neuf(&n, Nom::Global(a), ligne)?;
                        let e = if l.si("=") { l.p_ex(0)? } else { Ex { e: E::Nombre(0), ligne } };
                        p.debuts.push((a, e));
                    }
                    if !l.si(",") {
                        break;
                    }
                }
                l.fin()?;
            } else if l.si_mot("table") {
                let n = l.nom()?;
                l.veut("=")?;
                p.neuf(&n, Nom::Table, ligne)?;
                let _ = writeln!(p.donnees, "t_{n}:");
                loop {
                    l.sauter_fins();
                    if let Mot::Texte(t) = l.voit().clone() {
                        l.i += 1;
                        for c in t.chars() {
                            let _ = writeln!(p.donnees, "mot {}", code(c));
                        }
                    } else {
                        let e = l.p_ex(0)?;
                        let v = p.compte(&e)?;
                        let _ = writeln!(p.donnees, "mot {v}");
                    }
                    if !l.si(",") {
                        break;
                    }
                }
                l.fin()?;
            } else if l.si_mot("fonction") {
                let n = l.nom()?;
                l.veut("(")?;
                let mut args = Vec::new();
                while !l.si(")") {
                    args.push(l.nom()?);
                    if !l.si(",") {
                        l.veut(")")?;
                        break;
                    }
                }
                if args.len() > 5 {
                    return erreur(ligne, "{} : il n'y a pas le bon nombre de valeurs.", n);
                }
                let corps = l.p_bloc()?;
                if p.noms.contains_key(&n) || p.fonctions.insert(n.clone(), Fonction { args, corps, ligne }).is_some() {
                    return erreur(ligne, "Le nom {} sert déjà.", n);
                }
            } else {
                let m = match l.voit() {
                    Mot::Nom(n) => n.clone(),
                    m => format!("{m:?}"),
                };
                return erreur(ligne, "Le mot {} ne commence aucune phrase connue.", m);
            }
        }
    }
    fn neuf(&mut self, n: &str, x: Nom, ligne: usize) -> R<()> {
        if n == "mem" || self.fonctions.contains_key(n) || self.noms.insert(n.into(), x).is_some() { erreur(ligne, "Le nom {} sert déjà.", n) } else { Ok(()) }
    }
    fn compte(&self, e: &Ex) -> R<u16> {
        match self.simplifier(e, &|_| None)?.e {
            E::Nombre(v) => Ok(v),
            _ => erreur(e.ligne, "Il faut un nombre connu d'avance ici.", ""),
        }
    }
    /// Remplace les noms par ce qu'ils designent, et calcule d'avance ce qui peut l'etre.
    fn simplifier(&self, e: &Ex, local: &dyn Fn(&str) -> Option<usize>) -> R<Ex> {
        let n = e.ligne;
        let va = |x: &Ex| self.simplifier(x, local);
        let ex = |e: E| Ok(Ex { e, ligne: n });
        match &e.e {
            E::Nom(nom) => {
                if let Some(k) = local(nom) {
                    return ex(E::Local(k));
                }
                match self.noms.get(nom) {
                    Some(Nom::Const(v)) | Some(Nom::Tableau(v)) => ex(E::Nombre(*v)),
                    Some(Nom::Global(a)) => ex(E::Global(*a)),
                    Some(Nom::Table) => ex(E::Adresse(format!("t_{nom}"), 0)),
                    None => erreur(n, "Le nom {} n'est pas connu.", nom),
                }
            }
            E::Un(s, a) => {
                let a = va(a)?;
                match (*s, &a.e) {
                    ("-", E::Nombre(v)) => ex(E::Nombre(v.wrapping_neg())),
                    ("~", E::Nombre(v)) => ex(E::Nombre(!v)),
                    ("!", E::Nombre(v)) => ex(E::Nombre((*v == 0) as u16)),
                    ("-", _) => ex(E::Deux("-", Box::new(Ex { e: E::Nombre(0), ligne: n }), Box::new(a))),
                    ("~", _) => ex(E::Deux("^", Box::new(a), Box::new(Ex { e: E::Nombre(0xFFFF), ligne: n }))),
                    _ => ex(E::Deux("==", Box::new(a), Box::new(Ex { e: E::Nombre(0), ligne: n }))),
                }
            }
            E::Deux(s, a, b) => {
                let (mut a, mut b) = (va(a)?, va(b)?);
                if let (E::Nombre(x), E::Nombre(y)) = (&a.e, &b.e) {
                    return match deux(s, *x, *y) {
                        Some(v) => ex(E::Nombre(v)),
                        None => erreur(n, "On ne divise pas par zéro.", ""),
                    };
                }
                if let (E::Adresse(t, k), E::Nombre(y), "+" | "-") = (&a.e, &b.e, *s) {
                    return ex(E::Adresse(t.clone(), if *s == "+" { k.wrapping_add(*y) } else { k.wrapping_sub(*y) }));
                }
                // Le nombre a droite : c'est la que les instructions courtes le prennent.
                if matches!(*s, "+" | "*" | "&" | "|" | "^" | "==" | "!=") && matches!(a.e, E::Nombre(_) | E::Adresse(..)) {
                    std::mem::swap(&mut a, &mut b);
                }
                // (x + 3) + 4 : une seule addition.
                if let (E::Deux("+", x, y), "+", E::Nombre(k)) = (&a.e, *s, &b.e) {
                    if let E::Nombre(j) = y.e {
                        return ex(E::Deux("+", x.clone(), Box::new(Ex { e: E::Nombre(j.wrapping_add(*k)), ligne: n })));
                    }
                }
                match (*s, &b.e) {
                    ("+" | "-" | "|" | "^" | "<<" | ">>", E::Nombre(0)) | ("*" | "/", E::Nombre(1)) => return Ok(a),
                    ("-", E::Nombre(k)) => return ex(E::Deux("+", Box::new(a), Box::new(Ex { e: E::Nombre(k.wrapping_neg()), ligne: n }))),
                    ("*", E::Nombre(k)) if k.is_power_of_two() => return ex(E::Deux("<<", Box::new(a), Box::new(Ex { e: E::Nombre(k.trailing_zeros() as u16), ligne: n }))),
                    _ => {}
                }
                ex(E::Deux(s, Box::new(a), Box::new(b)))
            }
            E::Index(a, i) => {
                let i = va(i)?;
                if matches!(&a.e, E::Nom(m) if m == "mem") {
                    return ex(E::Index(Box::new(Ex { e: E::Nombre(0), ligne: n }), Box::new(i)));
                }
                ex(E::Index(Box::new(va(a)?), Box::new(i)))
            }
            E::Appel(f, l) => ex(E::Appel(f.clone(), l.iter().map(va).collect::<R<Vec<Ex>>>()?)),
            _ => Ok(e.clone()),
        }
    }
}

// ---- Ecrire les instructions ----

#[derive(Clone, Copy, Debug)]
enum Place {
    Registre(u8),
    Pile(usize),
}

struct Traduit<'a> {
    p: &'a mut Programme,
    s: String,
    etiquettes: usize,
    /// Les fonctions encore a ecrire.
    file: Vec<String>,
    connues: Vec<String>,
    outils: Vec<&'static str>,
    // La fonction en cours.
    places: Vec<Place>,
    portees: Vec<HashMap<String, usize>>,
    /// Le dernier registre ou l'on calcule ; les suivants sont a des variables.
    dernier: u8,
    pile: usize,
    pile_max: usize,
    feuille: bool,
    sorties: Vec<(String, String)>,
}

/// Une fonction appelle-t-elle autre chose ? Alors ses variables vont sur la pile. `pese` : combien de fois sert chaque variable.
struct Regard {
    appelle: bool,
    pese: Vec<(usize, u32)>,
    declare: usize,
}

fn dur(s: &str, b: &Ex) -> bool {
    // Ce que le processeur ne sait pas faire d'une instruction : multiplier, diviser, decaler d'un nombre qui change.
    matches!(s, "*" | "/" | "%") || matches!(s, "<<" | ">>") && !matches!(b.e, E::Nombre(_))
}

impl Traduit<'_> {
    fn dit(&mut self, t: impl std::fmt::Display) {
        let _ = writeln!(self.s, "{t}");
    }
    fn etiquette(&mut self) -> String {
        self.etiquettes += 1;
        format!("l_{}", self.etiquettes)
    }
    fn simple(&self, e: &Ex) -> R<Ex> {
        self.p.simplifier(e, &|n| self.portees.iter().rev().find_map(|p| p.get(n).copied()))
    }

    fn regarder(&mut self, l: &[Ph], poids: u32, r: &mut Regard) -> R<()> {
        fn ex(e: &Ex, poids: u32, r: &mut Regard) {
            match &e.e {
                E::Local(k) => r.pese.push((*k, poids)),
                E::Un(_, a) => ex(a, poids, r),
                E::Deux(s, a, b) => {
                    r.appelle |= dur(s, b);
                    ex(a, poids, r);
                    ex(b, poids, r);
                }
                E::Index(a, b) => {
                    ex(a, poids, r);
                    ex(b, poids, r);
                }
                E::Appel(n, l) => {
                    r.appelle |= n != "dessous";
                    l.iter().for_each(|e| ex(e, poids, r));
                }
                _ => {}
            }
        }
        self.portees.push(HashMap::new());
        for (p, n) in l {
            match p {
                P::Var(v) => {
                    for (nom, e) in v {
                        if let Some(e) = e {
                            ex(&self.simple(e)?, poids, r);
                        }
                        r.pese.push((r.declare, poids));
                        self.portees.last_mut().unwrap().insert(nom.clone(), r.declare);
                        r.declare += 1;
                    }
                }
                P::Met(a, b) => {
                    ex(&self.simple(a)?, poids, r);
                    ex(&self.simple(b)?, poids, r);
                }
                P::Seule(a) => ex(&self.simple(a)?, poids, r),
                P::Retourne(a) => {
                    if let Some(a) = a {
                        ex(&self.simple(a)?, poids, r);
                    }
                }
                P::Si(c, a, b) => {
                    ex(&self.simple(c)?, poids, r);
                    self.regarder(a, poids, r)?;
                    self.regarder(b, poids, r)?;
                }
                P::Tant(c, a, b) => {
                    if poids > 1 << 16 {
                        return erreur(*n, "Le texte est trop long.", "");
                    }
                    ex(&self.simple(c)?, poids * 8, r);
                    self.regarder(a, poids * 8, r)?;
                    self.regarder(b, poids * 8, r)?;
                }
                P::Bloc(a) => self.regarder(a, poids, r)?,
                P::Sors | P::Continue => {}
            }
        }
        self.portees.pop();
        Ok(())
    }

    fn fonction(&mut self, nom: &str) -> R<()> {
        let f = self.p.fonctions.remove(nom).unwrap();
        let args: HashMap<String, usize> = f.args.iter().enumerate().map(|(k, a)| (a.clone(), k)).collect();
        self.portees = vec![args.clone()];
        let mut r = Regard { appelle: false, pese: (0..f.args.len()).map(|k| (k, 1)).collect(), declare: f.args.len() };
        self.regarder(&f.corps, 1, &mut r)?;
        // Une fonction qui n'en appelle pas d'autre garde ses trois variables les plus utiles dans des registres.
        let mut total = vec![(0u32, 0usize); r.declare];
        for (k, x) in &r.pese {
            total[*k] = (total[*k].0 + x, *k);
        }
        total.sort_by_key(|x| (std::cmp::Reverse(x.0), x.1));
        self.feuille = !r.appelle;
        self.pile = !self.feuille as usize;
        let elus: Vec<usize> = if self.feuille { total.iter().filter(|x| !(3..f.args.len().max(3)).contains(&x.1)).take(3).map(|x| x.1).collect() } else { Vec::new() };
        let mut libres = vec![4u8, 3, 2];
        self.places = vec![Place::Pile(0); r.declare];
        // Le troisieme argument arrive deja dans r2 : s'il est elu, il y reste.
        if elus.contains(&2) && f.args.len() > 2 {
            self.places[2] = Place::Registre(2);
            libres.pop();
        }
        for k in 0..r.declare {
            if elus.contains(&k) && !(k == 2 && f.args.len() > 2) {
                self.places[k] = Place::Registre(libres.remove(0));
            } else if !elus.contains(&k) {
                self.places[k] = Place::Pile(self.pile);
                self.pile += 1;
            }
        }
        self.dernier = self.places.iter().filter_map(|p| if let Place::Registre(r) = p { Some(r - 1) } else { None }).min().unwrap_or(4);
        self.pile_max = self.pile;
        self.portees = vec![args];
        let avant = std::mem::take(&mut self.s);
        // Les arguments vont a leur place : d'abord ceux de la pile, puis les autres.
        let places = self.places.clone();
        for (k, p) in places.iter().enumerate().take(f.args.len()) {
            if let Place::Pile(x) = p {
                self.dit(format_args!("mets r{k}, [pile + {x}]"));
            }
        }
        for (k, p) in places.iter().enumerate().take(f.args.len()) {
            match p {
                Place::Registre(x) if *x as usize != k => self.dit(format_args!("copie r{x}, r{k}")),
                _ => {}
            }
        }
        let mut declare = f.args.len();
        let fin = self.etiquette();
        self.corps(&f.corps, &mut declare, &fin)?;
        self.dit(format_args!("{fin}:"));
        let corps = std::mem::replace(&mut self.s, avant);
        let n = self.pile_max;
        if n > 64 {
            return erreur(f.ligne, "La fonction {} a trop de variables.", nom);
        }
        self.dit(format_args!("f_{nom}:"));
        let bouger = |s: &mut Self, mut n: i32| while n != 0 {
            let k = n.clamp(-32, 31);
            s.dit(format_args!("ajoute pile, pile, {k}"));
            n -= k;
        };
        bouger(self, -(n as i32));
        if !self.feuille {
            self.dit("mets retour, [pile]");
        }
        self.s.push_str(&corps);
        if !self.feuille {
            self.dit("lis retour, [pile]");
        }
        bouger(self, n as i32);
        self.dit("rends");
        Ok(())
    }

    fn corps(&mut self, l: &[Ph], declare: &mut usize, fin: &str) -> R<()> {
        self.portees.push(HashMap::new());
        for (p, ligne) in l {
            match p {
                P::Var(v) => {
                    for (nom, e) in v {
                        let e = e.as_ref().map(|e| self.simple(e)).transpose()?;
                        let k = *declare;
                        *declare += 1;
                        if self.portees.last_mut().unwrap().insert(nom.clone(), k).is_some() {
                            return erreur(*ligne, "Le nom {} sert déjà.", nom);
                        }
                        if let Some(e) = e {
                            self.met_local(k, &e)?;
                        }
                    }
                }
                P::Met(a, b) => {
                    let (a, b) = (self.simple(a)?, self.simple(b)?);
                    match &a.e {
                        E::Local(k) => self.met_local(*k, &b)?,
                        E::Global(x) => {
                            let r = self.val(&b, 0)?;
                            self.dit(format_args!("charge r5, {}", *x as i16));
                            self.dit(format_args!("mets r{r}, [r5]"));
                        }
                        E::Index(t, i) => {
                            // La valeur, puis l'adresse ; ou l'inverse si l'adresse est la plus dure des deux.
                            if appelle(t) || appelle(i) {
                                let k = self.louer();
                                let r = self.val(&b, 0)?;
                                self.dit(format_args!("mets r{r}, [pile + {k}]"));
                                let (x, d) = self.adresse(t, i, 0)?;
                                let libre = if x == "r0" { "r1" } else { "r0" };
                                self.dit(format_args!("lis {libre}, [pile + {k}]"));
                                self.dit(format_args!("mets {libre}, [{x} + {d}]"));
                                self.pile -= 1;
                            } else {
                                let r = self.val(&b, 0)?;
                                let (x, d) = self.adresse(t, i, if r == 0 { 1 } else { 0 })?;
                                self.dit(format_args!("mets r{r}, [{x} + {d}]"));
                            }
                        }
                        _ => return erreur(*ligne, "On ne met rien à cet endroit.", ""),
                    }
                }
                P::Seule(e) => {
                    let e = self.simple(e)?;
                    self.val(&e, 0)?;
                }
                P::Si(c, a, b) => {
                    let c = self.simple(c)?;
                    let (sinon, apres) = (self.etiquette(), self.etiquette());
                    match c.e {
                        E::Nombre(0) => self.corps(b, &mut { *declare + compter(a) }, fin)?,
                        E::Nombre(_) => self.corps(a, &mut { *declare }, fin)?,
                        _ => {
                            self.saut(&c, false, &sinon)?;
                            self.corps(a, &mut { *declare }, fin)?;
                            if !b.is_empty() {
                                self.dit(format_args!("saute {apres}"));
                            }
                            self.dit(format_args!("{sinon}:"));
                            self.corps(b, &mut { *declare + compter(a) }, fin)?;
                            self.dit(format_args!("{apres}:"));
                        }
                    }
                    *declare += compter(a) + compter(b);
                }
                P::Tant(c, a, suite) => {
                    let c = self.simple(c)?;
                    let (tour, encore, test, sortie) = (self.etiquette(), self.etiquette(), self.etiquette(), self.etiquette());
                    let toujours = matches!(c.e, E::Nombre(1..));
                    if !toujours {
                        self.dit(format_args!("saute {test}"));
                    }
                    self.dit(format_args!("{tour}:"));
                    self.sorties.push((sortie.clone(), encore.clone()));
                    self.corps(a, declare, fin)?;
                    self.dit(format_args!("{encore}:"));
                    self.corps(suite, declare, fin)?;
                    self.dit(format_args!("{test}:"));
                    self.sorties.pop();
                    if toujours { self.dit(format_args!("saute {tour}")) } else { self.saut(&c, true, &tour)? }
                    self.dit(format_args!("{sortie}:"));
                }
                P::Retourne(e) => {
                    if let Some(e) = e {
                        let e = self.simple(e)?;
                        self.ev(&e, 0)?;
                    }
                    self.dit(format_args!("saute {fin}"));
                }
                P::Sors | P::Continue => {
                    let Some((s, c)) = self.sorties.last().cloned() else { return erreur(*ligne, "On ne sort d'aucune boucle ici.", "") };
                    self.dit(format_args!("saute {}", if matches!(p, P::Sors) { s } else { c }));
                }
                P::Bloc(a) => self.corps(a, declare, fin)?,
            }
        }
        self.portees.pop();
        Ok(())
    }
    fn met_local(&mut self, k: usize, e: &Ex) -> R<()> {
        match self.places[k] {
            Place::Registre(r) => {
                // i = i + 1 : une seule instruction.
                if let E::Deux("+", a, b) = &e.e {
                    if let (E::Local(j), E::Nombre(n)) = (&a.e, &b.e) {
                        if let (Place::Registre(x), -32..=31) = (self.places[*j], *n as i16) {
                            self.dit(format_args!("ajoute r{r}, r{x}, {}", *n as i16));
                            return Ok(());
                        }
                    }
                }
                let x = self.val(e, 0)?;
                if x != r {
                    self.dit(format_args!("copie r{r}, r{x}"));
                }
            }
            Place::Pile(p) => {
                let x = self.val(e, 0)?;
                self.dit(format_args!("mets r{x}, [pile + {p}]"));
            }
        }
        Ok(())
    }
    fn louer(&mut self) -> usize {
        self.pile += 1;
        self.pile_max = self.pile_max.max(self.pile);
        self.pile - 1
    }

    /// L'adresse de t[i] : un registre et un ecart. Peut se servir de `d` et de r5.
    fn adresse(&mut self, t: &Ex, i: &Ex, d: u8) -> R<(String, u16)> {
        // Ce qui est connu d'avance va dans l'ecart, ou dans une seule constante.
        let (mut base, mut ecart, mut reste): (Option<Ex>, u16, Vec<&Ex>) = (None, 0, Vec::new());
        for x in [t, i] {
            match &x.e {
                E::Nombre(v) => ecart = ecart.wrapping_add(*v),
                E::Adresse(..) if base.is_none() => base = Some(x.clone()),
                E::Deux("+", a, b) => {
                    if let E::Nombre(v) = b.e {
                        ecart = ecart.wrapping_add(v);
                        reste.push(a);
                    } else {
                        reste.push(x);
                    }
                }
                _ => reste.push(x),
            }
        }
        let court = ecart < 64 && (!reste.is_empty() || base.is_some());
        let mut fixe = match (&base, court) {
            (Some(b), _) => {
                let E::Adresse(n, k) = &b.e else { unreachable!() };
                let n = self.nom_de(n);
                Some(format!("{n} + {}", k.wrapping_add(if court { 0 } else { ecart })))
            }
            (None, false) => Some((ecart as i16).to_string()),
            _ => None,
        };
        let ecart = if court { ecart } else { 0 };
        let r = match reste[..] {
            [] => {
                self.dit(format_args!("charge r5, {}", fixe.take().unwrap()));
                return Ok(("r5".into(), ecart));
            }
            [a] => self.val(a, d)?,
            [a, b] => {
                let x = self.somme(a, b, d)?;
                x
            }
            _ => unreachable!(),
        };
        if let Some(f) = fixe {
            self.dit(format_args!("charge r5, {f}"));
            self.dit(format_args!("ajoute r5, r5, r{r}"));
            return Ok(("r5".into(), ecart));
        }
        Ok((format!("r{r}"), ecart))
    }
    fn somme(&mut self, a: &Ex, b: &Ex, d: u8) -> R<u8> {
        let e = Ex { e: E::Deux("+", Box::new(a.clone()), Box::new(b.clone())), ligne: a.ligne };
        self.val(&e, d)
    }
    fn nom_de(&mut self, n: &str) -> String {
        let Some(t) = n.strip_prefix('"') else { return n.to_string() };
        let k = self.p.textes.iter().position(|x| x == t).unwrap_or_else(|| {
            self.p.textes.push(t.to_string());
            self.p.textes.len() - 1
        });
        format!("x_{k}")
    }

    /// Un operande de droite sans calcul : le registre ou il est, ou r5 apres l'y avoir charge.
    fn facile(&mut self, e: &Ex) -> Option<u8> {
        match &e.e {
            E::Local(k) => match self.places[*k] {
                Place::Registre(r) => return Some(r),
                Place::Pile(p) => self.dit(format_args!("lis r5, [pile + {p}]")),
            },
            E::Nombre(v) => self.dit(format_args!("charge r5, {}", *v as i16)),
            E::Adresse(n, k) => {
                let n = self.nom_de(n);
                self.dit(format_args!("charge r5, {n} + {k}"));
            }
            E::Global(a) => {
                self.dit(format_args!("charge r5, {}", *a as i16));
                self.dit("lis r5, [r5]");
            }
            _ => return None,
        }
        Some(5)
    }
    /// La valeur dans un registre : celui de la variable si elle en a un, sinon `d`.
    fn val(&mut self, e: &Ex, d: u8) -> R<u8> {
        if let E::Local(k) = e.e {
            if let Place::Registre(r) = self.places[k] {
                return Ok(r);
            }
        }
        self.ev(e, d)?;
        Ok(d)
    }
    /// Deux valeurs, dans deux registres. Se sert de `d`, de `d` + 1 et de r5.
    fn paire(&mut self, a: &Ex, b: &Ex, d: u8) -> R<(u8, u8)> {
        if matches!(b.e, E::Local(_) | E::Nombre(_) | E::Adresse(..) | E::Global(_)) {
            let x = self.val(a, d)?;
            return Ok((x, self.facile(b).unwrap()));
        }
        if d < self.dernier && !appelle(b) {
            let x = self.val(a, d)?;
            return Ok((x, self.val(b, d + 1)?));
        }
        // Plus de registre, ou un appel qui les prendrait tous : le premier attend sur la pile.
        let x = self.val(a, d)?;
        let k = self.louer();
        self.dit(format_args!("mets r{x}, [pile + {k}]"));
        let y = self.val(b, d)?;
        if y != d {
            self.dit(format_args!("lis r{d}, [pile + {k}]"));
            self.pile -= 1;
            return Ok((d, y));
        }
        self.dit(format_args!("copie r5, r{d}"));
        self.dit(format_args!("lis r{d}, [pile + {k}]"));
        self.pile -= 1;
        Ok((d, 5))
    }

    fn ev(&mut self, e: &Ex, d: u8) -> R<()> {
        match &e.e {
            E::Nombre(v) => self.dit(format_args!("charge r{d}, {}", *v as i16)),
            E::Adresse(n, k) => {
                let n = self.nom_de(n);
                self.dit(format_args!("charge r{d}, {n} + {k}"));
            }
            E::Local(k) => match self.places[*k] {
                Place::Registre(r) if r != d => self.dit(format_args!("copie r{d}, r{r}")),
                Place::Pile(p) => self.dit(format_args!("lis r{d}, [pile + {p}]")),
                _ => {}
            },
            E::Global(a) => {
                self.dit(format_args!("charge r5, {}", *a as i16));
                self.dit(format_args!("lis r{d}, [r5]"));
            }
            E::Index(t, i) => {
                let (x, k) = self.adresse(t, i, d)?;
                self.dit(format_args!("lis r{d}, [{x} + {k}]"));
            }
            E::Appel(f, l) => self.appel(f, l, d, e.ligne)?,
            E::Deux(s @ ("&&" | "||"), ..) => {
                let _ = s;
                let (non, fin) = (self.etiquette(), self.etiquette());
                self.saut_d(e, false, &non, d)?;
                self.dit(format_args!("charge r{d}, 1"));
                self.dit(format_args!("saute {fin}"));
                self.dit(format_args!("{non}:"));
                self.dit(format_args!("charge r{d}, 0"));
                self.dit(format_args!("{fin}:"));
            }
            E::Deux(s, a, b) if dur(s, b) => {
                let outil = match *s {
                    "*" => "multiplie",
                    "/" => "divise",
                    "%" => "reste",
                    "<<" => "gauche",
                    _ => "droite",
                };
                if !self.outils.contains(&outil) {
                    self.outils.push(outil);
                }
                self.appel_brut(&format!("o_{outil}"), &[(**a).clone(), (**b).clone()], d)?;
            }
            E::Deux(s @ ("<<" | ">>"), a, b) => {
                let E::Nombre(n) = b.e else { unreachable!() };
                let mut x = self.val(a, d)?;
                let mut n = n.min(16);
                let gauche = *s == "<<";
                if n == 16 {
                    self.dit(format_args!("charge r{d}, 0"));
                    return Ok(());
                }
                if n >= 8 {
                    // Echanger les deux moities du mot, puis effacer celle qui ne sert plus.
                    self.dit(format_args!("echange r{d}, r{x}"));
                    self.dit(format_args!("charge r5, {}", if gauche { -256 } else { 255 }));
                    self.dit(format_args!("et r{d}, r{d}, r5"));
                    (x, n) = (d, n - 8);
                }
                while n > 0 {
                    if gauche {
                        self.dit(format_args!("ajoute r{d}, r{x}, r{x}"));
                        n -= 1;
                    } else if n >= 4 {
                        self.dit(format_args!("seizieme r{d}, r{x}"));
                        n -= 4;
                    } else {
                        self.dit(format_args!("moitie r{d}, r{x}"));
                        n -= 1;
                    }
                    x = d;
                }
            }
            E::Deux("+", a, b) if matches!(b.e, E::Nombre(k) if (-32..=31).contains(&(k as i16))) => {
                let E::Nombre(k) = b.e else { unreachable!() };
                let x = self.val(a, d)?;
                self.dit(format_args!("ajoute r{d}, r{x}, {}", k as i16));
            }
            E::Deux(s, a, b) => {
                let (mut x, mut y) = self.paire(a, b, d)?;
                let ordre = match *s {
                    "+" => "ajoute",
                    "-" => "retire",
                    "&" => "et",
                    "|" => "ou",
                    "^" | "==" | "!=" => "oux",
                    _ => "petit",
                };
                if matches!(*s, ">" | "<=") {
                    std::mem::swap(&mut x, &mut y);
                }
                let zero = matches!(b.e, E::Nombre(0)) && matches!(*s, "==" | "!=");
                if !zero {
                    self.dit(format_args!("{ordre} r{d}, r{x}, r{y}"));
                }
                match *s {
                    "==" | "<=" | ">=" => {
                        self.dit("charge r5, 1");
                        self.dit(format_args!("{} r{d}, r{}, r5", if *s == "==" { "dessous" } else { "oux" }, if zero { x } else { d }));
                    }
                    "!=" => {
                        self.dit("charge r5, 0");
                        self.dit(format_args!("dessous r{d}, r5, r{}", if zero { x } else { d }));
                    }
                    _ => {}
                }
            }
            E::Un(..) | E::Nom(_) => unreachable!("simplifie avant"),
        }
        Ok(())
    }
    fn appel(&mut self, f: &str, l: &[Ex], d: u8, ligne: usize) -> R<()> {
        // a < b sans signe : une instruction, pas un appel.
        if let ("dessous", [a, b]) = (f, l) {
            let (x, y) = self.paire(a, b, d)?;
            self.dit(format_args!("dessous r{d}, r{x}, r{y}"));
            return Ok(());
        }
        if !self.connues.iter().any(|x| x == f) {
            if !self.p.fonctions.contains_key(f) {
                return erreur(ligne, "Le nom {} n'est pas connu.", f);
            }
            self.connues.push(f.into());
            self.file.push(f.into());
        }
        let n = self.p.fonctions.get(f).map(|x| x.args.len());
        if n.is_some_and(|n| n != l.len()) {
            return erreur(ligne, "{} : il n'y a pas le bon nombre de valeurs.", f);
        }
        self.appel_brut(&format!("f_{f}"), l, d)
    }
    fn appel_brut(&mut self, f: &str, l: &[Ex], d: u8) -> R<()> {
        // Ce que l'on calculait attend sur la pile : l'autre prendra tous les registres.
        let garde: Vec<usize> = (0..d).map(|r| {
            let k = self.louer();
            self.dit(format_args!("mets r{r}, [pile + {k}]"));
            k
        }).collect();
        // Chaque valeur dans son registre ; un appel au milieu garde de lui-meme celles d'avant.
        for (k, a) in l.iter().enumerate() {
            self.ev(a, k as u8)?;
        }
        self.dit(format_args!("appelle {f}"));
        if d != 0 {
            self.dit(format_args!("copie r{d}, r0"));
        }
        for (r, k) in garde.iter().enumerate() {
            self.dit(format_args!("lis r{r}, [pile + {k}]"));
        }
        self.pile -= garde.len();
        Ok(())
    }

    /// Saute a `ou` si la condition est vraie (ou fausse, selon `si`).
    fn saut(&mut self, e: &Ex, si: bool, ou: &str) -> R<()> {
        self.saut_d(e, si, ou, 0)
    }
    fn saut_d(&mut self, e: &Ex, si: bool, ou: &str, d: u8) -> R<()> {
        match &e.e {
            E::Deux(s @ ("&&" | "||"), a, b) => {
                if (*s == "||") == si {
                    self.saut_d(a, si, ou, d)?;
                    self.saut_d(b, si, ou, d)?;
                } else {
                    let ici = self.etiquette();
                    self.saut_d(a, !si, &ici, d)?;
                    self.saut_d(b, si, ou, d)?;
                    self.dit(format_args!("{ici}:"));
                }
            }
            E::Deux(s @ ("==" | "!="), a, b) => {
                let r = if matches!(b.e, E::Nombre(0)) {
                    if let E::Deux("&&" | "||" | "==" | "!=" | "<" | ">" | "<=" | ">=", ..) = a.e {
                        // !(a < b) : le saut contraire.
                        return self.saut_d(a, si != (*s == "=="), ou, d);
                    }
                    self.val(a, d)?
                } else if let E::Nombre(k @ (1..=32 | 0xFFE1..)) = b.e {
                    let x = self.val(a, d)?;
                    self.dit(format_args!("ajoute r{d}, r{x}, {}", -(k as i16)));
                    d
                } else {
                    let (x, y) = self.paire(a, b, d)?;
                    self.dit(format_args!("oux r{d}, r{x}, r{y}"));
                    d
                };
                self.dit(format_args!("{} r{r}, {ou}", if (*s == "==") == si { "si_nul" } else { "si_non" }));
            }
            E::Deux(s @ ("<" | ">" | "<=" | ">="), a, b) => {
                let (mut x, mut y) = self.paire(a, b, d)?;
                if matches!(*s, ">" | "<=") {
                    std::mem::swap(&mut x, &mut y);
                }
                self.dit(format_args!("petit r{d}, r{x}, r{y}"));
                self.dit(format_args!("{} r{d}, {ou}", if matches!(*s, "<" | ">") == si { "si_non" } else { "si_nul" }));
            }
            _ => {
                let r = self.val(e, d)?;
                self.dit(format_args!("{} r{r}, {ou}", if si { "si_non" } else { "si_nul" }));
            }
        }
        Ok(())
    }
}

/// Le calcul de cette valeur appelle-t-il une fonction ?
fn appelle(e: &Ex) -> bool {
    match &e.e {
        E::Appel(n, l) => n != "dessous" || l.iter().any(appelle),
        E::Un(_, a) => appelle(a),
        E::Deux(s, a, b) => dur(s, b) || appelle(a) || appelle(b),
        E::Index(a, b) => appelle(a) || appelle(b),
        _ => false,
    }
}
/// Combien de variables ces phrases declarent.
fn compter(l: &[Ph]) -> usize {
    l.iter().map(|p| match &p.0 {
        P::Var(v) => v.len(),
        P::Si(_, a, b) | P::Tant(_, a, b) => compter(a) + compter(b),
        P::Bloc(a) => compter(a),
        _ => 0,
    }).sum()
}

/// Ce que le processeur ne sait pas faire tout seul, ecrit pour lui.
fn outil(n: &str) -> &'static str {
    match n {
        "multiplie" => "
o_multiplie:
  charge r2, 0
m1: si_nul r1, m3
  charge r3, 1
  et r3, r1, r3
  si_nul r3, m2
  ajoute r2, r2, r0
m2: ajoute r0, r0, r0
  moitie r1, r1
  saute m1
m3: copie r0, r2
  rends
",
        // Le signe a part ; puis, seize fois, un chiffre de plus.
        "divise" => "
o_divise:
  oux r4, r0, r1
  charge r5, 0
  petit r2, r0, r5
  si_nul r2, d1
  retire r0, r5, r0
d1: petit r2, r1, r5
  si_nul r2, d2
  retire r1, r5, r1
d2: charge r2, 0
  charge r3, 16
d3: ajoute r2, r2, r2
  charge r5, 0
  petit r5, r0, r5
  ajoute r2, r2, r5
  ajoute r0, r0, r0
  dessous r5, r2, r1
  si_non r5, d4
  retire r2, r2, r1
  ajoute r0, r0, 1
d4: ajoute r3, r3, -1
  si_non r3, d3
  charge r5, 0
  petit r4, r4, r5
  si_nul r4, d5
  retire r0, r5, r0
d5: rends
",
        "reste" => "
o_reste:
  ajoute pile, pile, -3
  mets retour, [pile]
  mets r0, [pile + 1]
  mets r1, [pile + 2]
  appelle o_divise
  lis r1, [pile + 2]
  appelle o_multiplie
  lis r1, [pile + 1]
  retire r0, r1, r0
  lis retour, [pile]
  ajoute pile, pile, 3
  rends
",
        "gauche" => "
o_gauche:
  si_nul r1, g2
g1: ajoute r0, r0, r0
  ajoute r1, r1, -1
  si_non r1, g1
g2: rends
",
        _ => "
o_droite:
  si_nul r1, h2
h1: moitie r0, r0
  ajoute r1, r1, -1
  si_non r1, h1
h2: rends
",
    }
}

/// Un programme en instructions, telles qu'on les ecrirait a la main.
pub fn ecrire(texte: &str) -> R<String> {
    let mut p = Programme::lire(texte)?;
    if !p.fonctions.contains_key("debut") {
        return erreur(1, "Il manque la fonction « debut ».", "");
    }
    let debuts = std::mem::take(&mut p.debuts);
    let mut t = Traduit { p: &mut p, s: String::new(), etiquettes: 0, file: vec!["debut".into()], connues: vec!["debut".into()], outils: Vec::new(), places: Vec::new(), portees: Vec::new(), dernier: 4, pile: 0, pile_max: 0, feuille: true, sorties: Vec::new() };
    t.dit(format_args!("charge pile, {}", PILE as i16));
    for (a, e) in &debuts {
        let e = t.simple(e)?;
        if appelle(&e) {
            return erreur(e.ligne, "Il faut un nombre connu d'avance ici.", "");
        }
        t.ev(&e, 0)?;
        t.dit(format_args!("charge r5, {}", *a as i16));
        t.dit("mets r0, [r5]");
    }
    t.dit("appelle f_debut\nfin_de_tout: saute fin_de_tout");
    while let Some(f) = t.file.pop() {
        t.fonction(&f)?;
    }
    let mut outils = std::mem::take(&mut t.outils);
    if outils.contains(&"reste") {
        for o in ["divise", "multiplie"] {
            if !outils.contains(&o) {
                outils.push(o);
            }
        }
    }
    let mut s = std::mem::take(&mut t.s);
    outils.iter().for_each(|o| s.push_str(outil(o)));
    s.push_str(&p.donnees);
    for (k, x) in p.textes.iter().enumerate() {
        let _ = writeln!(s, "x_{k}: mot {}", x.chars().map(|c| code(c).to_string()).chain(["0".into()]).collect::<Vec<_>>().join(", "));
    }
    Ok(s)
}

pub fn traduire(texte: &str, jeu: &Jeu) -> R<Objet> {
    let s = ecrire(texte)?;
    assembler(&s, jeu).map_err(|e| Erreur { ligne: 1, ..e })
}
