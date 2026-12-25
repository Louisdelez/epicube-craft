//! Le jass (lot G13) : trente-six cartes, quatre joueurs en deux equipes, face a face. Neuf levees font une donne de 157
//! points. On fournit la couleur demandee, ou l'on coupe ; le bour (le valet d'atout) n'est jamais force.
//!
//! Ce fichier ne connait que les cartes : `server::jeux_alpes` assied les joueurs et fait jouer les habitants.

/// Une carte : sa couleur (0 a 3) et son rang (0 : le six, 8 : l'as).
#[derive(Clone, Copy, PartialEq, Eq, Debug, PartialOrd, Ord)]
pub struct Carte(pub u8);

pub const COULEURS: [&str; 4] = ["cœur", "carreau", "pique", "trèfle"];
const SIGNES: [&str; 4] = ["♥", "♦", "♠", "♣"];
const RANGS: [&str; 9] = ["6", "7", "8", "9", "10", "Valet", "Dame", "Roi", "As"];
const VALET: u8 = 5;
const NEUF: u8 = 3;
/// Les points d'une donne, la derniere levee comprise.
pub const TOTAL: u32 = 157;

impl Carte {
    pub fn couleur(self) -> u8 {
        self.0 / 9
    }

    pub fn rang(self) -> u8 {
        self.0 % 9
    }

    pub fn nom(self) -> String {
        format!("{} {}", RANGS[self.rang() as usize], SIGNES[self.couleur() as usize])
    }

    pub fn points(self, atout: u8) -> u32 {
        if self.couleur() == atout {
            [0, 0, 0, 14, 10, 20, 3, 4, 11][self.rang() as usize]
        } else {
            [0, 0, 0, 0, 10, 2, 3, 4, 11][self.rang() as usize]
        }
    }

    /// Sa force dans une levee ou l'on a demande `demande` : l'atout passe tout, le bour puis le neuf d'abord.
    fn force(self, atout: u8, demande: u8) -> u8 {
        let r = self.rang();
        if self.couleur() == atout {
            100 + match r { VALET => 20, NEUF => 19, _ => r }
        } else if self.couleur() == demande {
            10 + r
        } else {
            0
        }
    }
}

/// Une donne en cours. Les places 0 et 2 jouent contre 1 et 3.
#[derive(Clone, Debug)]
pub struct Donne {
    pub mains: [Vec<Carte>; 4],
    pub atout: u8,
    /// Qui a ouvert la levee, et ses cartes dans l'ordre.
    pub ouvre: usize,
    pub levee: Vec<Carte>,
    pub points: [u32; 2],
}

impl Donne {
    /// Bat et donne ; celui qui ouvre (`premier`) a choisi l'atout ou il est le plus fort.
    pub fn donner(mut graine: u32, premier: usize) -> Donne {
        let mut jeu: Vec<Carte> = (0..36).map(Carte).collect();
        for i in (1..36).rev() {
            graine = crate::util::hash(graine as i32, i as i32, 0x3A55, graine);
            jeu.swap(i, graine as usize % (i + 1));
        }
        let mut mains: [Vec<Carte>; 4] = std::array::from_fn(|k| jeu[k * 9..k * 9 + 9].to_vec());
        mains.iter_mut().for_each(|m| m.sort());
        let atout = (0..4u8).max_by_key(|c| mains[premier].iter().filter(|x| x.couleur() == *c).map(|x| 8 + x.points(*c)).sum::<u32>()).unwrap_or(0);
        Donne { mains, atout, ouvre: premier, levee: vec![], points: [0; 2] }
    }

    /// A qui de jouer ; None : la donne est finie.
    pub fn tour(&self) -> Option<usize> {
        self.mains.iter().any(|m| !m.is_empty()).then_some((self.ouvre + self.levee.len()) % 4)
    }

    /// Les cartes que cette place a le droit de poser.
    pub fn permises(&self, place: usize) -> Vec<Carte> {
        let main = &self.mains[place];
        let Some(demande) = self.levee.first().map(|c| c.couleur()) else { return main.clone() };
        let suit: Vec<Carte> = main.iter().copied().filter(|c| c.couleur() == demande).collect();
        if demande == self.atout {
            // Le bour seul n'est pas force : on peut se defausser.
            return if suit.iter().all(|c| c.rang() == VALET) { main.clone() } else { suit };
        }
        if suit.is_empty() {
            // On ne coupe pas plus bas qu'un atout deja pose, sauf si l'on n'a que cela.
            let haut = self.levee.iter().filter(|c| c.couleur() == self.atout).map(|c| c.force(self.atout, demande)).max().unwrap_or(0);
            let l: Vec<Carte> = main.iter().copied().filter(|c| c.couleur() != self.atout || c.force(self.atout, demande) > haut).collect();
            return if l.is_empty() { main.clone() } else { l };
        }
        main.iter().copied().filter(|c| c.couleur() == demande || c.couleur() == self.atout).collect()
    }

    /// Pose une carte. Some((la place qui prend la levee, ses points)) quand la quatrieme tombe.
    pub fn poser(&mut self, carte: Carte) -> Option<(usize, u32)> {
        let place = self.tour()?;
        self.mains[place].retain(|c| *c != carte);
        self.levee.push(carte);
        if self.levee.len() < 4 {
            return None;
        }
        let (demande, atout) = (self.levee[0].couleur(), self.atout);
        let k = (0..4).max_by_key(|k| (self.levee[*k].force(atout, demande), 4 - k)).unwrap_or(0);
        let gagne = (self.ouvre + k) % 4;
        let derniere = self.mains.iter().all(|m| m.is_empty());
        let points = self.levee.iter().map(|c| c.points(atout)).sum::<u32>() + if derniere { 5 } else { 0 };
        self.points[gagne % 2] += points;
        (self.ouvre, self.levee) = (gagne, vec![]);
        Some((gagne, points))
    }

    /// Ce que joue un habitant : la plus petite carte qui prend la levee si elle vaut la peine, sinon la moins chere.
    pub fn conseil(&self, place: usize) -> Option<Carte> {
        let l = self.permises(place);
        let demande = self.levee.first().map(|c| c.couleur());
        let force = |c: &Carte| c.force(self.atout, demande.unwrap_or(c.couleur()));
        if demande.is_none() {
            // Il ouvre d'un as, sinon de sa plus faible.
            return l.iter().copied().find(|c| c.rang() == 8 && c.couleur() != self.atout).or_else(|| l.iter().copied().min_by_key(|c| (c.points(self.atout), force(c))));
        }
        let mieux = (0..self.levee.len()).max_by_key(|k| force(&self.levee[*k]))?;
        let a_nous = (self.ouvre + mieux) % 2 == place % 2;
        let enjeu: u32 = self.levee.iter().map(|c| c.points(self.atout)).sum();
        let passe = l.iter().copied().filter(|c| force(c) > force(&self.levee[mieux])).min_by_key(|c| force(c));
        match passe {
            Some(c) if !a_nous && (enjeu >= 4 || c.couleur() != self.atout) => Some(c),
            _ => l.iter().copied().min_by_key(|c| (c.points(self.atout) as i32 * if a_nous { -1 } else { 1 }, force(c))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// G13 : mille donnes se jouent jusqu'au bout, chacune vaut 157 points, chaque carte posee etait permise.
    #[test]
    fn mille_donnes_de_157() {
        for g in 0..1000u32 {
            let mut d = Donne::donner(g, g as usize % 4);
            let mut vues: Vec<Carte> = d.mains.iter().flatten().copied().collect();
            vues.sort();
            assert!(vues.windows(2).all(|p| p[0] != p[1]) && vues.len() == 36);
            let mut n = 0;
            while let Some(p) = d.tour() {
                let c = d.conseil(p).expect("une carte");
                assert!(d.permises(p).contains(&c) && d.mains[p].contains(&c));
                d.poser(c);
                n += 1;
            }
            assert_eq!((n, d.points[0] + d.points[1]), (36, TOTAL));
        }
    }

    #[test]
    fn on_fournit_et_le_bour_reste_libre() {
        let c = |coul: u8, r: u8| Carte(coul * 9 + r);
        let mut d = Donne { mains: [vec![c(0, 0)], vec![c(0, 4), c(1, 2), c(2, 1)], vec![c(1, 5), c(3, 3)], vec![c(1, 0), c(2, 8)]], atout: 1, ouvre: 0, levee: vec![], points: [0; 2] };
        d.poser(c(0, 0));
        assert_eq!(d.permises(1), vec![c(0, 4), c(1, 2)], "la couleur, ou l'atout");
        d.poser(c(1, 2));
        assert_eq!(d.permises(3), vec![c(2, 8)], "on ne coupe pas plus bas");
        d.poser(c(1, 5));
        assert_eq!(d.poser(c(2, 8)), Some((2, 31)), "le bour prend tout");
        d.levee = vec![c(1, 8)];
        d.mains[2] = vec![c(1, 5), c(3, 3)];
        assert_eq!(d.permises(2).len(), 2, "le bour seul n'est pas force");
    }
}
