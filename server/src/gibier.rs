//! Le gibier (fiche S8) : chaque espece sauvage peuple chaque region, et la chasse l'y entame. Les lois sont dans
//! `science::vivant::peuple` (croissance logistique, `Stock`).
//!
//! - **Ce qu'une region porte** suit la loi de Damuth (1981) : plus une bete est grosse, moins il y en a au kilometre carre.
//! - **Comme elle revient** suit celle de Hennemann (1983) : une grosse bete fait peu de petits ; un lapin se refait en quelques
//!   annees, un ours en vingt.
//! - Les voisines comblent un peu les vides : trois pour cent de ce qui manque, chaque annee.
//! - La ou il en reste la moitie, il en nait deux fois moins ; la ou il n'en reste pas, on n'en voit plus.
//!
//! Approximations : le poids d'une bete se tire de sa taille ; pas de saison des amours, d'ages ni de sexes ; les chasseurs du
//! jeu (le loup) ne comptent pas dans les pertes. Une region est un carre de deux kilometres.
use crate::*;
use glam::DVec3 as Vec3;
use shared::mobs::{self as mk, Espece};
use shared::science::vivant::peuple::Stock;
use shared::usa::dits::dit;
use std::path::Path;

/// Le cote d'une region : deux kilometres.
const COTE: i32 = 11;
/// Ce qui vient des regions d'a cote (part de ce qui manque, par an).
const VOISINES: f64 = 0.03;
/// Au moins tant de tetes : les hardes du jeu sont plus serrees que les vraies.
const MOINS: f64 = 12.0;

/// Une region, une espece : ce qu'il en reste (1 : tout ce que le pays porte), et quand on l'a compte.
pub(crate) type Gibier = HashMap<(i32, i32, Espece), (f64, f64)>;

fn fichier(dir: &Path, dim: shared::terre::Terre) -> std::path::PathBuf {
    dir.join(format!("gibier_d{dim}.txt"))
}

pub(crate) fn lire(dir: &Path, dim: shared::terre::Terre) -> Gibier {
    let lu = crate::disque::lire(&fichier(dir, dim), |octets| {
        let texte = std::str::from_utf8(octets).ok()?;
        texte.lines().filter(|l| !l.trim().is_empty()).map(|l| {
            let m: Vec<&str> = l.split_whitespace().collect();
            let [x, z, e, n, j] = m[..] else { return None };
            Some(((x.parse().ok()?, z.parse().ok()?, e.parse().ok()?), (n.parse::<f64>().ok().filter(|n| (0.0..=1.0).contains(n))?, j.parse::<f64>().ok().filter(|j| j.is_finite())?)))
        }).collect::<Option<Gibier>>()
    });
    if let crate::disque::Lu::Bon(v) = lu { v } else { Gibier::new() }
}

pub(crate) fn ecrire(dir: &Path, dim: shared::terre::Terre, g: &Gibier) {
    let chemin = fichier(dir, dim);
    if g.is_empty() && !chemin.exists() {
        return;
    }
    let mut l: Vec<_> = g.iter().collect();
    l.sort_by_key(|x| *x.0);
    let texte: String = l.iter().map(|((x, z, e), (n, j))| format!("{x} {z} {e} {n} {j}\n")).collect();
    crate::disque::ecrire_en_gardant_plus_tard(chemin, texte.into_bytes());
}

/// Le poids d'une bete (kg), d'apres sa boite : un corps en remplit le dixieme.
pub(crate) fn poids(e: Espece) -> f64 {
    let (demi, haut) = mk::size(e);
    (100.0 * (2.0 * demi).powi(2) * haut).max(0.05)
}

/// Combien de tetes une region porte (Damuth, les mangeurs d'herbe).
pub(crate) fn tetes(e: Espece) -> f64 {
    let km2 = (2f64.powi(COTE) / 1000.0).powi(2);
    (10f64.powf(4.23) * (1000.0 * poids(e)).powf(-0.75) * km2).max(MOINS)
}

/// Ce qu'une espece rare gagne en un an (Hennemann).
pub(crate) fn elan(e: Espece) -> f64 {
    (4.9 * (1000.0 * poids(e)).powf(-0.2622)).min(3.0)
}

fn region(e: Espece, x: f64, z: f64) -> (i32, i32, Espece) {
    (x.floor() as i32 >> COTE, z.floor() as i32 >> COTE, e)
}

impl Server {
    /// Ce qu'il reste de cette espece ici, de 0 a 1.
    pub(crate) fn gibier(&self, e: Espece, x: f64, z: f64) -> f64 {
        if !self.vrai_vivant() {
            return 1.0;
        }
        let Some((n, jour)) = self.world.gibier.get(&region(e, x, z)) else { return 1.0 };
        let ans = ((self.horloge_jours() - jour) * self.rythme_du_vivant() / 365.0).clamp(0.0, 200.0);
        // (Les voisines d'abord : sans elles, une region videe le resterait.)
        let n = n + (1.0 - n) * (1.0 - (-VOISINES * ans).exp());
        let mut s = Stock { n, r: elan(e), k: 1.0 };
        s.vivre(ans, 0.0);
        s.n.clamp(0.0, 1.0)
    }

    /// Une bete sauvage est tombee sous les coups d'un joueur.
    pub(crate) fn gibier_tue(&mut self, id: u32, e: Espece, at: Vec3) {
        if !self.vrai_vivant() || shared::terre::fige(self.dim) {
            return;
        }
        let avant = self.gibier(e, at.x, at.z);
        let n = (avant - 1.0 / tetes(e)).max(0.0);
        let jour = self.horloge_jours();
        self.world.gibier.insert(region(e, at.x, at.z), (n, jour));
        let nom = mk::label(e);
        if avant > 0.5 && n <= 0.5 {
            self.info(id, &dit("{} : il n'en reste que la moitié par ici. Il faut des années pour qu'ils reviennent.", &[&nom]));
        } else if avant > 0.0 && n <= 0.0 {
            self.info(id, &dit("{} : c'était le dernier de la région.", &[&nom]));
        }
    }

    /// Cette naissance-la a-t-elle lieu ? D'autant moins souvent qu'il en reste peu.
    pub(crate) fn gibier_nait(&mut self, e: Espece, x: f64, z: f64) -> bool {
        let n = self.gibier(e, x, z);
        n >= 1.0 || self.rng.chance(n)
    }
}

#[cfg(test)]
mod essai {
    use super::*;

    /// Un lapin se refait en quelques annees, un ours en vingt ; une region porte cent fois plus de lapins ; ce qu'on vide se
    /// repeuple par les voisines ; et tout se garde.
    #[test]
    fn la_chasse_vide_et_la_region_se_refait() {
        let mut srv = Server::new(3, None);
        let ici = Vec3::new(100.0, 70.0, 100.0);
        for (e, nom) in [(mk::USAGI, "lapin"), (mk::KAMOSHIKA, "chevre des monts"), (mk::OKAMI, "loup"), (mk::HIGUMA, "ours")] {
            println!("{nom} : {:.1} kg, {:.0} par region, {:.2} par an", poids(e), tetes(e), elan(e));
        }
        assert!(tetes(mk::USAGI) > 4.0 * tetes(mk::HIGUMA) && elan(mk::USAGI) > 2.0 * elan(mk::HIGUMA));
        assert_eq!(srv.gibier(mk::HIGUMA, 100.0, 100.0), 1.0);
        for _ in 0..tetes(mk::HIGUMA).ceil() as u32 {
            srv.gibier_tue(1, mk::HIGUMA, ici);
        }
        assert_eq!(srv.gibier(mk::HIGUMA, 100.0, 100.0), 0.0);
        assert!(!srv.gibier_nait(mk::HIGUMA, 100.0, 100.0));
        assert_eq!((srv.gibier(mk::USAGI, 100.0, 100.0), srv.gibier(mk::HIGUMA, 9000.0, 100.0)), (1.0, 1.0), "ni les lapins, ni les ours d'ailleurs");
        let mut n = Vec::new();
        for ans in [1u64, 5, 10, 20, 40] {
            srv.day = 365 * ans;
            n.push(srv.gibier(mk::HIGUMA, 100.0, 100.0));
        }
        println!("les ours reviennent, apres 1, 5, 10, 20 et 40 ans : {n:.2?}");
        assert!(n[0] < 0.1 && n[1] < 0.5 && n[4] > 0.9 && n.windows(2).all(|w| w[0] < w[1]));
        // Il s'ecrit et se relit.
        let d = Path::new(env!("CARGO_MANIFEST_DIR")).join("../target/essais-gibier");
        std::fs::create_dir_all(&d).unwrap();
        ecrire(&d, 7, &srv.world.gibier);
        assert_eq!(lire(&d, 7), srv.world.gibier);
        // La regle eteinte, tout revient.
        srv.game.0[shared::gamerules::VRAI_VIVANT] = 0;
        srv.day = 0;
        assert_eq!(srv.gibier(mk::HIGUMA, 100.0, 100.0), 1.0);
    }

    /// Chasser une bete par le vrai coup la decompte ; une bete tenue par un eleveur ne compte pas.
    #[test]
    fn un_vrai_coup_la_decompte() {
        for (tenue, compte) in [(false, true), (true, false)] {
            let mut srv = Server::new(9, None);
            srv.spawning = false;
            srv.world.ensure((0, 0));
            let (tx, _rx) = mpsc::channel();
            let mut c = Client::new(tx, [4.5, 200.0, 4.5]);
            c.ready = true;
            c.last_hit = Instant::now() - Duration::from_secs(2);
            srv.clients.insert(1, c);
            srv.spawn_mob(mk::YAGI, Vec3::new(5.5, 200.0, 5.5), 0.0, 1.0);
            let i = srv.mobs.len() - 1;
            srv.etat_de(i).unwrap().tenue = tenue;
            let m = srv.mobs[i].id;
            srv.attack_with(1, m, false);
            for _ in 0..40 {
                srv.tick += 1;
                srv.tick_mobs();
            }
            assert!(!srv.mobs.iter().any(|x| x.id == m && !x.dead), "morte");
            assert_eq!(!srv.world.gibier.is_empty(), compte);
        }
    }
}
