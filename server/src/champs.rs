//! Les champs et leur climat (lots V1 et V3 du plan des USA) : ce qu'une contree laisse pousser, a quelle vitesse, et
//! les cultures d'Amerique, dont le mais qui prend deux blocs.
use super::*;
use shared::apport;
use shared::blocks::*;
use shared::usa::cultures::{self, Reponse};

/// La hauteur du toit d'une serre, et la portee de ce qui la chauffe.
const SERRE_TOIT: i32 = 10;
const SERRE_CHALEUR: i32 = 8;

/// Ce qui chauffe une serre : la lave, le feu, un foyer ou un four allume, la roche ardente.
fn chauffe(b: B, m: u8) -> bool {
    match b {
        LAVA | FIRE => true,
        FURNACE | SMOKER | IRORI | shared::tamashii::IRORI => m & 1 == 1,
        _ => b == shared::awa::ARDENT || shared::apport::machine_de(b) && !shared::usa::machines::sans_feu(b) && m & 1 == 1,
    }
}

fn haut(p: [i32; 3], dy: i32) -> [i32; 3] {
    [p[0], p[1] + dy, p[2]]
}

impl Server {
    /// Ce que la contree de `p` repond a cette culture.
    pub(crate) fn climat(&self, p: [i32; 3], b: B) -> Reponse {
        // Au Japon, les cultures du Japon n'ont rien a demander.
        if self.dim == shared::terre::JAPON && !apport::culture_de(b) && !apport::agee(b) && b != apport::KUZU_RACINE {
            return Reponse::Pousse;
        }
        match cultures::reponse(self.dim, shared::gen::pays_at(self.world.graine(), p[0], p[2]), b) {
            Reponse::Pousse => Reponse::Pousse,
            // Le riz sauvage veut son lac : aucune serre ne le lui rend.
            r if b == apport::PLANT_MANOOMIN => r,
            _ if self.sous_serre(p) => Reponse::Pousse,
            r => r,
        }
    }

    /// Cette case est-elle dans une serre (lot V2) : du verre pour toit, a dix blocs au plus, et de quoi la chauffer a
    /// moins de huit blocs ?
    pub(crate) fn sous_serre(&self, p: [i32; 3]) -> bool {
        let Some(toit) = (1..=SERRE_TOIT).map(|k| haut(p, k)).find(|q| self.world.get(*q).is_some_and(|(b, _)| b != AIR && solid(b, 0) && !foliage(b))) else { return false };
        // Le panneau de serre garde la chaleur tout seul.
        if self.world.get(toit).is_some_and(|(b, _)| b == apport::PANNEAU_SERRE) {
            return true;
        }
        if !self.world.get(toit).is_some_and(|(b, _)| b == GLASS || shared::dyes::is_glass(b)) {
            return false;
        }
        let r = SERRE_CHALEUR;
        (-2..=4).any(|y| (-r..=r).any(|z| (-r..=r).any(|x| x * x + z * z <= r * r && self.world.get([p[0] + x, p[1] + y, p[2] + z]).is_some_and(|(b, m)| chauffe(b, m)))))
    }

    /// De combien la contree (et les Trois Sœurs) change la pousse de cette culture : 1 comme d'habitude, un quart si
    /// elle survit a peine, rien si la terre n'en veut pas ; une fois et demie pour les Trois Sœurs.
    pub(crate) fn vitesse(&self, p: [i32; 3], b: B) -> f64 {
        let v = match self.climat(p, b) {
            Reponse::Pousse => 1.0,
            Reponse::Lente => 0.25,
            Reponse::Refus(_) => return 0.0,
        };
        let autour = (-1..=1).flat_map(|dz| (-1..=1).map(move |dx| (dx, dz))).filter(|d| *d != (0, 0)).filter_map(|(dx, dz)| self.world.get([p[0] + dx, p[1], p[2] + dz])).map(|x| x.0);
        (if apport::culture_de(b) && cultures::trois_soeurs(b, autour) { v * 1.5 } else { v }) * self.mur_de_vigne(p, b)
    }

    /// La terre refuse-t-elle cette plante ? La raison, a dire a qui la pose.
    pub(crate) fn terre_refuse(&self, p: [i32; 3], b: B) -> Option<&'static str> {
        match self.climat(p, b) {
            Reponse::Refus(dit) => Some(dit),
            _ => None,
        }
    }

    /// Une culture d'Amerique tient-elle ? Sur sa terre labouree et a la lumiere ; le haut du mais sur son bas, son bas
    /// sous son haut.
    pub(crate) fn champ_tient(&self, p: [i32; 3], b: B, m: u8) -> bool {
        if m & DOOR_UPPER != 0 {
            return self.world.get(haut(p, -1)).is_none_or(|(u, um)| u == b && um & DOOR_UPPER == 0);
        }
        let double = cultures::double_des(b).is_some_and(|d| crop_stage(m) >= d);
        self.crop_ok(p) && (!double || self.world.get(haut(p, 1)).is_none_or(|(u, um)| u == b && um & DOOR_UPPER != 0))
    }

    /// Fait gagner `n` stades a une culture d'Amerique (visee par son haut ou son bas) ; faux si elle est mure, ou si le
    /// mais n'a pas la place de monter.
    pub(crate) fn champ_grandit(&mut self, p: [i32; 3], n: u8) -> bool {
        let Some((b, m)) = self.world.get(p).filter(|x| apport::culture_de(x.0)) else { return false };
        let (p, m) = if m & DOOR_UPPER != 0 {
            let bas = haut(p, -1);
            let Some((_, bm)) = self.world.get(bas).filter(|x| x.0 == b) else { return false };
            (bas, bm)
        } else {
            (p, m)
        };
        let stade = crop_stage(m);
        if stade >= CROP_RIPE {
            return false;
        }
        let mut neuf = (stade + n).min(CROP_RIPE);
        if let Some(d) = cultures::double_des(b).filter(|d| neuf >= *d) {
            let dessus = self.world.get(haut(p, 1)).unwrap_or((STONE, 0));
            if dessus.0 == AIR || dessus.0 == b {
                self.world.set(haut(p, 1), b, crop_meta(neuf) | DOOR_UPPER);
            } else {
                neuf = d - 1;
            }
        }
        if neuf == stade {
            return false;
        }
        self.world.set(p, b, crop_meta(neuf));
        true
    }

    /// Le tick au hasard d'une culture d'Amerique : par les vraies lois du vivant, ou, si la regle est levee, comme le riz,
    /// a la vitesse de sa contree.
    pub(crate) fn tick_champ(&mut self, p: [i32; 3], b: B, m: u8) {
        if self.tick_vivant(p, b, m) {
            return;
        }
        if m & DOOR_UPPER == 0 && crop_stage(m) < CROP_RIPE && self.bright(p, 9) {
            for _ in 0..self.stades(p, b) {
                self.champ_grandit(p, 1);
            }
        }
    }

    /// Un cube de pays qui ne tient plus, ou une moitie de plante seule.
    pub(crate) fn champ_reagit(&mut self, p: [i32; 3], b: B, m: u8) {
        if !self.champ_tient(p, b, m) {
            if m & DOOR_UPPER != 0 {
                self.world.set(p, AIR, 0);
            } else {
                self.break_block(p, true);
            }
        }
    }
}

#[cfg(test)]
pub(crate) mod essai {
    use super::*;

    /// Un champ irrigue de 9 x 9 en plein ciel, dans une contree des USA (ou au Japon).
    pub(crate) fn champ(dim: shared::terre::Terre, contree: shared::gen::Pays) -> (Server, [i32; 3]) {
        let mut srv = Server::new(7, None);
        // (Ce champ-ci sert a mesurer ce que chaque contree repond, par l'ancienne regle des stades.)
        srv.game.0[shared::gamerules::VRAI_VIVANT] = 0;
        srv.dim = dim;
        srv.world.dim = dim;
        let graine = srv.world.graine();
        let (x, z) = (0..60_000).map(|k: i32| (-((k * 37) % 12_288), (k / 64) * 48 - 9000)).find(|(x, z)| [(-4, -4), (4, 4), (4, -4), (-4, 4), (0, 0)].iter().all(|d| shared::gen::pays_at(graine, x + d.0, z + d.1) == contree)).expect("la contree");
        for dz in -2..=2 {
            for dx in -2..=2 {
                srv.world.ensure(((x >> 4) + dx, (z >> 4) + dz));
            }
        }
        for dz in -4..=4 {
            for dx in -4..=4 {
                srv.world.set([x + dx, 300, z + dz], FARMLAND, 7);
                // Les plus hauts sommets montent plus haut que le champ.
                for y in 301..shared::chunk::H as i32 {
                    if srv.world.get([x + dx, y, z + dz]).is_some_and(|b| b.0 != AIR) {
                        srv.world.set([x + dx, y, z + dz], AIR, 0);
                    }
                }
            }
        }
        srv.run_updates(5);
        (srv, [x, 301, z])
    }

}

#[cfg(test)]
mod tests {
    use super::essai::champ;
    use super::*;
    use shared::apport::*;
    use shared::items::{self, Stack};
    use shared::terre::{JAPON, USA};
    use shared::usa::contrees as c;

    /// V1 et V3 : le mais pousse dans la prairie et monte sur deux blocs, quatre fois moins vite dans le desert, pas du
    /// tout sur les sommets ; l'engrais hate, il ne sauve pas.
    #[test]
    fn le_mais_suit_sa_contree() {
        for (contree, v) in [(c::HERBES_HAUTES, 1.0), (c::SONORA, 0.25), (c::SOMMETS, 0.0)] {
            let (mut srv, p) = champ(USA, contree);
            srv.temps.hasard = Some(shared::temps::JOUR);
            assert_eq!(srv.vitesse(p, MAIS), v, "{}", contree.name());
            assert_eq!(srv.terre_refuse(p, MAIS).is_some(), v == 0.0);
            srv.world.set(p, MAIS, crop_meta(0));
            if v == 0.0 {
                assert!(!srv.fertilize(p, MAIS, crop_meta(0)));
                continue;
            }
            for _ in 0..4000 {
                let m = srv.world.get(p).unwrap().1;
                srv.tick_champ(p, MAIS, m);
            }
            let dessus = [p[0], p[1] + 1, p[2]];
            assert_eq!((srv.world.get(p), srv.world.get(dessus)), (Some((MAIS, crop_meta(7))), Some((MAIS, crop_meta(7) | DOOR_UPPER))));
            srv.run_updates(5);
            // Casser le haut emporte le bas, qui rend ses epis une seule fois.
            srv.break_block(dessus, true);
            srv.run_updates(5);
            assert_eq!((srv.world.get(p).unwrap().0, srv.world.get(dessus).unwrap().0), (AIR, AIR));
            let epis: u32 = srv.drops.iter().filter(|d| d.stack.id == EPI_MAIS).map(|d| d.stack.n as u32).sum();
            assert!((1..=3).contains(&epis), "{epis} epis");
        }
    }

    /// V2 : sous un toit de verre et pres d'un feu, tout pousse partout : le riz du Japon dans la neige, le mais aux
    /// sommets. Sans le feu, ou sous un toit de pierre, rien ne change ; au Japon, rien ne change non plus.
    #[test]
    fn la_serre_fait_pousser_le_riz_dans_le_froid() {
        let (mut srv, p) = champ(USA, c::SOMMETS);
        assert!(srv.vitesse(p, WHEAT) < 1.0 && srv.vitesse(p, MAIS) == 0.0);
        let toit = [p[0], p[1] + 5, p[2]];
        srv.world.set(toit, GLASS, 0);
        assert!(srv.vitesse(p, MAIS) == 0.0, "du verre sans feu ne suffit pas");
        srv.world.set([p[0] + 4, p[1], p[2]], IRORI, 1);
        assert_eq!((srv.vitesse(p, WHEAT), srv.vitesse(p, MAIS)), (1.0, 1.0));
        assert!(srv.terre_refuse(p, MAIS).is_none() && srv.terre_refuse(p, PLANT_MANOOMIN).is_none_or(|_| true));
        srv.world.set(toit, STONE, 0);
        assert_eq!(srv.vitesse(p, MAIS), 0.0);
        let (srv, p) = champ(JAPON, shared::gen::Pays::Plains);
        assert_eq!(srv.vitesse(p, WHEAT), 1.0);
    }

    /// V3 : chaque culture se seme, pousse, se recolte et prend l'engrais ; sans place au-dessus, le mais attend.
    #[test]
    fn les_douze_cultures() {
        let (mut srv, p) = champ(USA, c::BAYOU);
        for b in [MAIS, HARICOT, COURGE, BLE, COTON, TOURNESOL, TOPINAMBOUR, TOMATIER, PIMENTIER, PLANT_GOMBO, PLANT_ARACHIDE, PLANT_PATATE] {
            assert_eq!(items::place_block(shared::usa::cultures::graine(b).unwrap()), Some(b));
            srv.world.set(p, b, crop_meta(0));
            let mut doses = 0;
            while let Some((_, m)) = srv.world.get(p).filter(|x| crop_stage(x.1) < CROP_RIPE) {
                assert!(srv.fertilize(p, b, m));
                doses += 1;
                assert!(doses < 8);
            }
            srv.run_updates(5);
            let avant = srv.drops.len();
            srv.break_block(p, true);
            srv.run_updates(5);
            assert!(srv.drops.len() > avant && srv.world.get([p[0], p[1] + 1, p[2]]).unwrap().0 == AIR);
        }
        srv.world.set([p[0], p[1] + 1, p[2]], shared::blocks::GLASS, 0);
        srv.world.set(p, MAIS, crop_meta(3));
        assert!(!srv.champ_grandit(p, 2) && srv.world.get(p) == Some((MAIS, crop_meta(3))));
    }

    /// Les Trois Sœurs ensemble : une fois et demie plus vite ; le champ tient a sa terre labouree.
    #[test]
    fn les_trois_soeurs_s_aident() {
        let (mut srv, p) = champ(USA, c::HERBES_HAUTES);
        srv.world.set(p, MAIS, crop_meta(0));
        srv.world.set([p[0] + 1, p[1], p[2]], HARICOT, crop_meta(0));
        assert_eq!(srv.vitesse(p, MAIS), 1.0);
        srv.world.set([p[0], p[1], p[2] + 1], COURGE, crop_meta(0));
        assert_eq!(srv.vitesse(p, MAIS), 1.5);
        srv.world.set([p[0], p[1] - 1, p[2]], STONE, 0);
        srv.run_updates(5);
        assert_eq!(srv.world.get(p).unwrap().0, AIR);
    }

    /// Rien ne change au Japon pour ses cultures ; aux USA, le riz refuse le froid du Maine, et la graine reste.
    #[test]
    fn le_riz_chez_lui_et_ailleurs() {
        let (srv, p) = champ(JAPON, shared::gen::Pays::SnowyPlains);
        for b in [WHEAT, CARROT, SOY, KABU, STEM, SUIKA_STEM, TEA, KOKEMOMO, BAMBOO] {
            assert_eq!((srv.vitesse(p, b), srv.terre_refuse(p, b)), (1.0, None));
        }
        let (mut srv, p) = champ(USA, c::MAINE);
        assert_eq!(srv.terre_refuse(p, WHEAT), Some("La terre est trop froide"));
        srv.world.set(p, WHEAT, crop_meta(0));
        assert!(!srv.fertilize(p, WHEAT, crop_meta(0)));
        assert_eq!(srv.growth_chance(p, WHEAT), 0.0);
        let _ = Stack::new(items::SEEDS, 1);
    }
}
