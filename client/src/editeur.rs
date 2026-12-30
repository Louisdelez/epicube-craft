//! Un texte que l'on ecrit dans l'application « Code » : ses lignes, son curseur, ce qu'il fut ; et les couleurs des deux langages des
//! puces, le circuit et son programme (`science::informatique`).
use shared::science::informatique as info;

/// Une lettre du texte : sa ligne, son rang.
pub type Lieu = (usize, usize);

/// Un texte que l'on ecrit : ses lignes, le curseur, l'autre bout du choix, la premiere ligne montree, et ce qu'il fut.
#[derive(Clone, Default)]
pub struct Texte {
    pub lignes: Vec<Vec<char>>,
    pub ici: Lieu,
    pub ancre: Option<Lieu>,
    /// La premiere ligne montree, et la premiere colonne.
    pub haut: usize,
    pub gauche: usize,
    passe: Vec<(String, Lieu)>,
    futur: Vec<(String, Lieu)>,
    /// Une suite de lettres se defait d'un coup.
    pub lancee: bool,
}

impl Texte {
    pub fn de(t: &str) -> Texte {
        Texte { lignes: t.split('\n').map(|l| l.chars().collect()).collect(), ..Default::default() }
    }
    pub fn dit(&self) -> String {
        self.lignes.iter().map(|l| l.iter().collect::<String>()).collect::<Vec<_>>().join("\n")
    }
    pub fn retenir(&mut self, lettre: bool) {
        if !(lettre && self.lancee) {
            self.passe.push((self.dit(), self.ici));
            if self.passe.len() > 200 {
                self.passe.remove(0);
            }
        }
        self.lancee = lettre;
        self.futur.clear();
    }
    pub fn defaire(&mut self, refaire: bool) {
        let (de, vers) = if refaire { (&mut self.futur, &mut self.passe) } else { (&mut self.passe, &mut self.futur) };
        let Some((t, ici)) = de.pop() else { return };
        vers.push((self.lignes.iter().map(|l| l.iter().collect::<String>()).collect::<Vec<_>>().join("\n"), self.ici));
        self.lignes = Texte::de(&t).lignes;
        (self.ici, self.ancre, self.lancee) = (ici, None, false);
    }
    /// Ce qui est choisi, du debut a la fin.
    pub fn choix(&self) -> Option<(Lieu, Lieu)> {
        self.ancre.filter(|a| *a != self.ici).map(|a| (a.min(self.ici), a.max(self.ici)))
    }
    pub fn choisi(&self) -> Option<String> {
        let (a, b) = self.choix()?;
        Some((a.0..=b.0).map(|l| {
            let x = &self.lignes[l];
            x[if l == a.0 { a.1 } else { 0 }..if l == b.0 { b.1 } else { x.len() }].iter().collect::<String>()
        }).collect::<Vec<_>>().join("\n"))
    }
    /// Efface ce qui est choisi ; faux s'il n'y a rien.
    pub fn oter(&mut self) -> bool {
        let Some((a, b)) = self.choix() else { return false };
        let reste = self.lignes[b.0].split_off(b.1);
        self.lignes[a.0].truncate(a.1);
        self.lignes[a.0].extend(reste);
        self.lignes.drain(a.0 + 1..b.0 + 1);
        (self.ici, self.ancre) = (a, None);
        true
    }
    pub fn ecrire(&mut self, t: &str) {
        self.oter();
        for c in t.chars() {
            match c {
                '\n' => {
                    let reste = self.lignes[self.ici.0].split_off(self.ici.1);
                    self.lignes.insert(self.ici.0 + 1, reste);
                    self.ici = (self.ici.0 + 1, 0);
                }
                '\t' => {
                    for _ in 0..2 {
                        self.lignes[self.ici.0].insert(self.ici.1, ' ');
                        self.ici.1 += 1;
                    }
                }
                c if c.is_control() => {}
                c => {
                    self.lignes[self.ici.0].insert(self.ici.1, c);
                    self.ici.1 += 1;
                }
            }
        }
        self.ancre = None;
    }
    /// Entree : la ligne d'apres commence sous celle-ci.
    pub fn a_la_ligne(&mut self) {
        let l = &self.lignes[self.ici.0][..self.ici.1];
        let blancs = l.iter().take_while(|c| **c == ' ').count() + if l.iter().rev().find(|c| **c != ' ') == Some(&'{') { 2 } else { 0 };
        self.ecrire(&format!("\n{}", " ".repeat(blancs)));
    }
    pub fn effacer(&mut self, avant: bool) {
        if self.oter() {
            return;
        }
        let ici = self.ici;
        self.ancre = Some(ici);
        self.bouger(if avant { -1 } else { 1 }, 0);
        self.oter();
        self.ancre = None;
    }
    pub fn bouger(&mut self, dx: i32, dy: i32) {
        let (mut l, mut c) = self.ici;
        match dx {
            1 if c < self.lignes[l].len() => c += 1,
            1 if l + 1 < self.lignes.len() => (l, c) = (l + 1, 0),
            -1 if c > 0 => c -= 1,
            -1 if l > 0 => (l, c) = (l - 1, self.lignes[l - 1].len()),
            _ => {}
        }
        if dy != 0 {
            l = (l as i32 + dy).clamp(0, self.lignes.len() as i32 - 1) as usize;
            c = c.min(self.lignes[l].len());
        }
        self.ici = (l, c);
    }
    pub fn montrer(&mut self, rangs: usize) {
        self.haut = self.haut.min(self.ici.0).max((self.ici.0 + 1).saturating_sub(rangs));
    }
    /// Le mot autour de cette lettre.
    pub fn mot_en(&self, l: Lieu) -> (Lieu, Lieu) {
        let x = &self.lignes[l.0];
        let bon = |c: &char| c.is_alphanumeric() || *c == '_';
        let (mut a, mut b) = (l.1.min(x.len()), l.1.min(x.len()));
        while a > 0 && bon(&x[a - 1]) {
            a -= 1;
        }
        while b < x.len() && bon(&x[b]) {
            b += 1;
        }
        if a == b {
            b = (b + 1).min(x.len());
        }
        ((l.0, a), (l.0, b))
    }
    /// Va au mot d'avant ou d'apres.
    pub fn sauter(&mut self, dx: i32) {
        let bon = |c: char| c.is_alphanumeric() || c == '_';
        let lettre = |t: &Texte| if dx > 0 { t.lignes[t.ici.0].get(t.ici.1).copied() } else { t.ici.1.checked_sub(1).map(|k| t.lignes[t.ici.0][k]) };
        let mut vu = false;
        loop {
            match lettre(self) {
                Some(c) if bon(c) => vu = true,
                _ if vu => return,
                None => return self.bouger(dx, 0),
                _ => {}
            }
            self.bouger(dx, 0);
        }
    }
    /// Les lignes que touche le choix, ou celle du curseur.
    fn touchees(&self) -> (usize, usize) {
        self.choix().map_or((self.ici.0, self.ici.0), |(a, b)| (a.0, if b.1 == 0 && b.0 > a.0 { b.0 - 1 } else { b.0 }))
    }
    /// Met, ou enleve, « // » devant ces lignes.
    pub fn commenter(&mut self) {
        let (a, b) = self.touchees();
        let vide = |l: &[char]| l.iter().all(|c| *c == ' ');
        let deja = self.lignes[a..=b].iter().filter(|l| !vide(l)).all(|l| l.iter().collect::<String>().trim_start().starts_with("//"));
        for l in &mut self.lignes[a..=b] {
            if vide(l) {
                continue;
            }
            let k = l.iter().take_while(|c| **c == ' ').count();
            if deja {
                l.drain(k..(k + if l.get(k + 2) == Some(&' ') { 3 } else { 2 }).min(l.len()));
            } else {
                l.splice(k..k, "// ".chars());
            }
        }
        self.ici.1 = self.ici.1.min(self.lignes[self.ici.0].len());
        self.ancre = self.ancre.map(|x| (x.0, x.1.min(self.lignes[x.0].len())));
    }
    /// Decale ces lignes de deux cases, vers la droite ou la gauche.
    pub fn decaler(&mut self, droite: bool) {
        let (a, b) = self.touchees();
        for l in &mut self.lignes[a..=b] {
            if droite {
                l.splice(0..0, [' ', ' ']);
            } else {
                let n = l.iter().take(2).take_while(|c| **c == ' ').count();
                l.drain(..n);
            }
        }
        self.ici.1 = self.ici.1.min(self.lignes[self.ici.0].len());
        self.ancre = self.ancre.map(|x| (x.0, x.1.min(self.lignes[x.0].len())));
    }
    /// Monte ou descend ces lignes ; ou les double.
    pub fn deplacer(&mut self, dy: i32) {
        let (a, b) = self.touchees();
        if dy < 0 && a > 0 {
            self.lignes[a - 1..=b].rotate_left(1);
        } else if dy > 0 && b + 1 < self.lignes.len() {
            self.lignes[a..=b + 1].rotate_right(1);
        } else {
            return;
        }
        self.ici.0 = (self.ici.0 as i32 + dy) as usize;
        self.ancre = self.ancre.map(|x| ((x.0 as i32 + dy) as usize, x.1));
    }
    pub fn doubler(&mut self) {
        let (a, b) = self.touchees();
        let l: Vec<Vec<char>> = self.lignes[a..=b].to_vec();
        let n = l.len();
        self.lignes.splice(b + 1..b + 1, l);
        self.ici.0 += n;
        self.ancre = self.ancre.map(|x| (x.0 + n, x.1));
    }
    /// Toutes les places ou ce texte se lit, sans regarder les majuscules ni les accents.
    pub fn chercher(&self, t: &str) -> Vec<(Lieu, Lieu)> {
        let t: Vec<char> = info::masque::nu(t).chars().collect();
        if t.is_empty() {
            return Vec::new();
        }
        let mut v = Vec::new();
        for (l, x) in self.lignes.iter().enumerate() {
            let x: Vec<char> = x.iter().map(|c| info::masque::nu(c.encode_utf8(&mut [0; 4])).chars().next().unwrap_or(*c)).collect();
            let mut k = 0;
            while k + t.len() <= x.len() {
                if x[k..k + t.len()] == t[..] {
                    v.push(((l, k), (l, k + t.len())));
                    k += t.len();
                } else {
                    k += 1;
                }
            }
        }
        v
    }
}

/// Les mots des deux langages, sans accents.
pub const MOTS: &str = " puce bloc plus moins entree sortie bus const constante fil registre memoire rom durable ecran touches oscillateur eveil selon si sinon a de par ohms hz khz mhz programme plume var table fonction retourne tant que pour boucle sors continue mem machine mots registres instruction mot place adresse ";

/// Ce qui ne va pas, dans la langue du joueur : la ligne, puis la phrase.
pub fn redite(e: &str) -> String {
    let coupe = e.split_once(", Ligne ").and_then(|(ou, r)| Some((ou, r.split_once(" : ")?)));
    match coupe {
        Some((ou, (n, quoi))) if matches!(ou, "Circuit" | "Programme") => crate::redire(format!("{ou}, Ligne {n} : {}", crate::redire(quoi.into()))),
        _ => crate::redire(e.into()),
    }
}

pub fn nombre_de(x: f64) -> String {
    if x >= 100.0 { format!("{x:.0}") } else if x >= 10.0 { format!("{x:.1}") } else { format!("{x:.2}") }.replace('.', ",")
}

/// Une ligne, en morceaux d'une couleur : ce qu'on se dit, les mots du langage, les nombres, les textes, le reste.
pub fn couleurs(l: &[char]) -> Vec<(usize, [f32; 4])> {
    const DIT: [f32; 4] = [0.45, 0.6, 0.45, 1.0];
    const MOT: [f32; 4] = [1.0, 0.78, 0.42, 1.0];
    const NOMBRE: [f32; 4] = [0.5, 0.8, 0.95, 1.0];
    const TEXTE: [f32; 4] = [0.85, 0.62, 0.85, 1.0];
    const NOM: [f32; 4] = [0.9, 0.91, 0.94, 1.0];
    const SIGNE: [f32; 4] = [0.62, 0.66, 0.76, 1.0];
    let mut v = Vec::new();
    let mut i = 0;
    while i < l.len() {
        let c = l[i];
        let (n, rgb) = if c == '/' && l.get(i + 1) == Some(&'/') {
            (l.len() - i, DIT)
        } else if c == '"' {
            (l[i + 1..].iter().position(|x| *x == '"').map_or(l.len() - i, |k| k + 2), TEXTE)
        } else if c.is_alphanumeric() || c == '_' {
            let n = l[i..].iter().take_while(|x| x.is_alphanumeric() || **x == '_').count();
            let mot = info::masque::nu(&l[i..i + n].iter().collect::<String>());
            (n, if c.is_ascii_digit() { NOMBRE } else if MOTS.contains(&format!(" {mot} ")) { MOT } else { NOM })
        } else {
            (1, SIGNE)
        };
        v.push((n, rgb));
        i += n;
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn un_texte_s_ecrit_et_se_defait() {
        let mut t = Texte::de("");
        t.retenir(false);
        t.ecrire("fonction debut() {");
        t.a_la_ligne();
        t.ecrire("var é");
        assert_eq!(t.dit(), "fonction debut() {\n  var é");
        t.defaire(false);
        assert_eq!(t.dit(), "");
        t.defaire(true);
        assert_eq!(t.lignes.len(), 2);
        // Tout choisir, tout effacer.
        t.retenir(false);
        (t.ancre, t.ici) = (Some((0, 0)), (1, 7));
        t.effacer(true);
        assert_eq!(t.dit(), "");
        // Commenter, decaler, deplacer, doubler, chercher.
        let mut t = Texte::de("un\n  deux\ntrois");
        t.ici = (1, 3);
        t.commenter();
        assert_eq!(t.dit(), "un\n  // deux\ntrois");
        t.commenter();
        t.deplacer(-1);
        assert_eq!((t.dit().as_str(), t.ici.0), ("  deux\nun\ntrois", 0));
        t.doubler();
        t.decaler(false);
        assert_eq!(t.dit(), "  deux\ndeux\nun\ntrois");
        assert_eq!(t.chercher("DEUX").len(), 2);
        assert_eq!(t.mot_en((1, 2)), ((1, 0), (1, 4)));
        t.ici = (1, 4);
        t.sauter(-1);
        assert_eq!(t.ici, (1, 0));
        for l in ["s = ~b // non", "fil a : 4 = \"x\"", ""] {
            let l: Vec<char> = l.chars().collect();
            assert_eq!(couleurs(&l).iter().map(|c| c.0).sum::<usize>(), l.len());
        }
    }
}
