//! Le vrai compost : ce qu'on y jette compte pour son poids, et il lui faut des mois.
//!
//! - Le bac tient soixante-dix kilos de dechets frais, en sept couches de dix. Une poignee de graines n'y change rien ; une brassee
//!   de feuilles, un peu ; une citrouille, presque une couche.
//! - Plein, il murit a la chaleur du lieu, que les microbes suivent comme dans la terre (RothC, `science::vivant::sol`) : trois mois d'un
//!   bel ete, neuf si l'hiver s'en mele, un an a la montagne. On lit, selon les jardins, de trois a douze mois.
//! - La date se garde avec le monde : il murit aussi quand personne n'est la. Il y perd plus de la moitie de son poids.
//! - Mur, il rend vingt-huit kilos de compost, en quatre brassees (`COMPOST_MUR`), a la main d'un coup ou une a une dans la tremie dessous.
//!   Une brassee fume un metre carre de champ : un peu d'azote tout de suite, le reste au fil des ans.
//!
//! La regle `vrai_vivant` le met en service ; sans elle (et dans l'Astral), un bac murit en vingt ticks, comme avant.
use super::*;
use shared::apport::COMPOST_MUR;
use shared::blocks::{B, COMPOSTER, FARMLAND};
use shared::items::Id;
use shared::planete::air::GRADIENT;
use shared::science::vivant::sol::{self, chaleur};
use shared::usa::dits::dit;

type P3 = [i32; 3];

/// Ce que tient une couche (kg de dechets frais).
const COUCHE: f64 = 10.0;
/// Les brassees d'un bac mur, de sept kilos chacune.
pub(crate) const DOSES: u8 = 4;
/// Ce qu'il lui faut de jours a vingt degres.
const MURIR: f64 = 90.0;
/// Ce qu'une terre porte d'azote, mur ou non, sans en vouloir davantage (g par metre carre).
const ASSEZ: f64 = 40.0;
/// Le pas du calcul (jours), et le plus qu'on attende la ou il ne fait que geler.
const PAS: u64 = 5;
const JAMAIS: u64 = 730;

/// Ce que devient le cran `m` d'un bac ou l'on jette une de ces choses.
pub(crate) fn cran(rng: &mut Rng, vrai: bool, m: u8, id: Id) -> u8 {
    let n = if vrai {
        let couches = (shared::pesee::kilos(&Stack::new(id, 1)) / COUCHE).min(7.0);
        couches as u8 + rng.chance(couches.fract()) as u8
    } else {
        (m == 0 || rng.d() < items::compost_chance(id)) as u8
    };
    m.saturating_add(n).min(7)
}

/// Les jours que met a murir un tas dont chaque jour a la chaleur que dit `degres`.
fn jours(degres: impl Fn(u64) -> f64) -> u64 {
    let (mut fait, mut jour) = (0.0, 0);
    while fait < MURIR && jour < JAMAIS {
        fait += PAS as f64 * (chaleur(degres(jour)) / chaleur(20.0)).min(1.3);
        jour += PAS;
    }
    jour
}

impl Server {
    /// Le bac en `p` est plein : le jour ou il sera mur se decide maintenant.
    fn compost_plein(&mut self, p: P3) {
        let ici = self.day;
        let n = jours(|j| {
            let (_, haut, n) = self.climat_le(p, ici + j);
            n.degres as f64 - GRADIENT as f64 * haut
        });
        self.world.composts.insert(p, self.horloge_jours() + n as f64);
    }

    /// Le composteur en `pos` passe au cran `level` ; au septieme, il est plein et murit.
    pub(crate) fn compost_to(&mut self, pos: P3, level: u8) {
        self.world.set(pos, COMPOSTER, level.min(7));
        self.sound(pos, shared::proto::sound::BLOC, shared::proto::sound::BLOC_COMPOST_COUCHE);
        if level >= 7 && self.vrai_vivant() {
            self.compost_plein(pos);
        } else if level >= 7 {
            self.world.schedule(pos, COMPOSTER, 20, 0);
        }
    }

    /// Une fois par seconde, ce qui est mur se voit.
    pub(crate) fn tick_composts(&mut self) {
        if self.tick % TPS as u64 != 11 || self.world.composts.is_empty() {
            return;
        }
        let jour = self.horloge_jours();
        for (p, quand) in self.world.composts.iter().map(|(p, j)| (*p, *j)).collect::<Vec<_>>() {
            match self.world.get(p) {
                Some((COMPOSTER, 7)) if quand >= 0.0 && jour >= quand => {
                    self.world.composts.insert(p, -(DOSES as f64));
                    self.world.set(p, COMPOSTER, 8);
                    self.sound(p, shared::proto::sound::BLOC, shared::proto::sound::BLOC_COMPOST_PRET);
                }
                Some((COMPOSTER, 7 | 8)) | None => {}
                Some(_) => {
                    self.world.composts.remove(&p);
                }
            }
        }
    }

    /// Ce que dit un bac plein a qui le regarde de pres.
    pub(crate) fn compost_attend(&mut self, id: u32, p: P3) {
        if !self.vrai_vivant() {
            return;
        }
        if self.world.composts.get(&p).is_none_or(|j| *j < 0.0) {
            self.compost_plein(p);
        }
        let reste = (self.world.composts[&p] - self.horloge_jours()).ceil().max(1.0);
        self.info(id, &dit("Le compost mûrit : encore {} jours.", &[&reste.to_string()]));
    }

    /// Les doses que garde un bac mur.
    pub(crate) fn doses_du_compost(&self, p: P3) -> u8 {
        if !self.vrai_vivant() {
            return 1;
        }
        self.world.composts.get(&p).filter(|j| **j < 0.0).map_or(DOSES, |j| (-j) as u8)
    }

    /// Ce qu'un bac mur rend : du vrai compost, ou l'engrais d'avant.
    pub(crate) fn rendu_du_compost(&self) -> Id {
        if self.vrai_vivant() { COMPOST_MUR } else { items::FERTILIZER }
    }

    /// Une brassee de compost va a la terre de ce champ, ou de la culture qui y pousse.
    pub(crate) fn epandre(&mut self, id: u32, p: P3, b: B) -> bool {
        let terre = if b == FARMLAND { p } else { [p[0], p[1] - 1, p[2]] };
        if !self.vrai_vivant() || self.world.get(terre).is_none_or(|x| x.0 != FARMLAND) {
            return false;
        }
        self.champ_rattrape(terre);
        let s = &mut self.champ_mut(terre).sol;
        if s.offre[0] + s.frais_n > ASSEZ {
            self.info(id, &dit("Cette terre en a déjà assez.", &[]));
            return true;
        }
        s.apporter(&sol::COMPOST, shared::pesee::kilos(&Stack::new(COMPOST_MUR, 1)));
        self.consume_held(id);
        self.sound(p, shared::proto::sound::BLOC, shared::proto::sound::BLOC_COMPOST_COUCHE);
        true
    }

    /// On en tire `n` doses ; la derniere partie, le bac est vide.
    pub(crate) fn compost_vide(&mut self, p: P3, n: u8) {
        let reste = self.doses_du_compost(p).saturating_sub(n);
        if reste > 0 {
            self.world.composts.insert(p, -(reste as f64));
        } else {
            self.world.composts.remove(&p);
            self.world.set(p, COMPOSTER, 0);
        }
        self.sound(p, shared::proto::sound::BLOC, shared::proto::sound::BLOC_COMPOST_VIDE);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::blocks::{self, AIR, STONE};
    use shared::gamerules::VRAI_VIVANT;

    fn bac(vrai: bool) -> (Server, P3, std::sync::mpsc::Receiver<ServerMsg>) {
        let mut srv = Server::new(7, None);
        let p = [8, 301, 8];
        srv.world.ensure((0, 0));
        for (x, z) in (0..16).flat_map(|x| (0..16).map(move |z| (x, z))) {
            srv.world.set([x, 300, z], STONE, 0);
            (301..306).for_each(|y| {
                srv.world.set([x, y, z], AIR, 0);
            });
        }
        srv.world.set(p, COMPOSTER, 0);
        srv.game.set(VRAI_VIVANT, if vrai { "true" } else { "false" }).unwrap();
        let (tx, rx) = std::sync::mpsc::channel();
        let mut c = Client::new(tx, [8.5, 301.0, 6.5]);
        c.ready = true;
        srv.clients.insert(1, c);
        (srv, p, rx)
    }

    /// Un bel ete, quatre mois ; rempli en octobre a Zurich, le compost attend le milieu de l'ete ; a Davos, plus d'un an ; sous un gel
    /// sans fin, il ne murit pas.
    #[test]
    fn il_murit_a_la_chaleur() {
        let an = |moyenne: f64, ample: f64, depuis: f64| jours(move |j| moyenne - ample * ((depuis + j as f64 - 20.0) / 365.25 * std::f64::consts::TAU).cos());
        let (ete, automne, davos) = (an(9.5, 9.3, 121.0), an(9.5, 9.3, 274.0), an(3.5, 8.5, 121.0));
        println!("mai a Zurich {ete} j, octobre {automne} j, Davos {davos} j, tropiques {} j", jours(|_| 27.0));
        assert!((100..=140).contains(&ete) && (240..=300).contains(&automne) && (365..=480).contains(&davos), "{ete} {automne} {davos}");
        assert!((60..=90).contains(&jours(|_| 27.0)) && jours(|_| -20.0) == JAMAIS);
    }

    /// Les choses y comptent pour leur poids : une graine, presque rien ; un tas de feuilles, une part de couche.
    #[test]
    fn il_se_remplit_au_poids() {
        let mut rng = Rng(7);
        for id in [items::SEEDS, items::WHEAT_ITEM, items::CARROT_ITEM, items::APPLE, blocks::TALLGRASS as Id, blocks::KABOCHA as Id, shared::woods::leaves(0) as Id, blocks::WARA as Id, items::FERTILIZER] {
            println!("{} : {:.3} kg", items::name(id), shared::pesee::kilos(&Stack::new(id, 1)));
        }
        let montees = |rng: &mut Rng, id: Id| (0..4000).map(|_| cran(rng, true, 0, id) as u32).sum::<u32>() as f64 / 4000.0;
        let kg = |id: Id| shared::pesee::kilos(&Stack::new(id, 1));
        for id in [items::WHEAT_ITEM, items::CARROT_ITEM] {
            let (vu, du) = (montees(&mut rng, id), kg(id) / COUCHE);
            assert!((vu - du.min(7.0)).abs() < 0.03, "{} : {vu} pour {du}", items::name(id));
        }
        assert!(montees(&mut rng, items::SEEDS) < 0.05);
        // Ailleurs, l'ancienne regle : le premier dechet prend toujours.
        assert_eq!(cran(&mut rng, false, 0, items::SEEDS), 1);
    }

    /// Plein, il dit combien de jours il lui faut ; il n'est pas mur avant, il l'est ensuite, meme si le monde a dormi ; il rend ses doses a
    /// la main, ou une a une ; et sa date se garde.
    #[test]
    fn plein_il_attend_ses_mois() {
        let (mut srv, p, rx) = bac(true);
        srv.compost_to(p, 7);
        let quand = srv.world.composts[&p];
        let reste = quand - srv.horloge_jours();
        assert!((60.0..=730.0).contains(&reste), "{reste} jours");
        srv.run_updates(40);
        assert!(srv.farm_use(1, p, p, COMPOSTER, 7));
        assert!(rx.try_iter().any(|m| matches!(&m, ServerMsg::Info { text } if text.contains("mûrit"))), "il dit ce qu'il attend");
        let mur = |srv: &mut Server| {
            srv.tick = 11;
            srv.tick_composts();
            srv.world.get(p).unwrap().1
        };
        assert_eq!(mur(&mut srv), 7);
        srv.day = quand as u64 + 1;
        assert_eq!(mur(&mut srv), 8);
        // Une dose a la tremie, le reste a la main.
        srv.compost_vide(p, 1);
        assert_eq!((srv.world.get(p).unwrap().1, srv.doses_du_compost(p)), (8, DOSES - 1));
        assert!(srv.farm_use(1, p, p, COMPOSTER, 8));
        assert_eq!(srv.world.get(p), Some((COMPOSTER, 0)));
        assert!(srv.drops.iter().any(|d| d.stack.id == COMPOST_MUR && d.stack.n == DOSES - 1) && srv.world.composts.is_empty());
        // Une brassee de sept kilos fume son metre carre : un peu d'azote tout de suite, bien plus a venir ; une seule suffit.
        let (champ, main) = ([4, 300, 4], Stack::new(COMPOST_MUR, DOSES));
        assert!((DOSES as f64 * shared::pesee::kilos(&main) - 0.4 * 7.0 * COUCHE).abs() < 1e-6, "il a perdu plus de la moitie de son poids");
        srv.world.set(champ, FARMLAND, 0);
        let azote = |srv: &mut Server| {
            let s = &srv.champ_mut(champ).sol;
            [s.offre[0], s.frais_n]
        };
        let avant = azote(&mut srv);
        let c = srv.clients.get_mut(&1).unwrap();
        (c.sel, c.inv[0]) = (0, Some(main));
        assert!(srv.farm_use(1, champ, champ, FARMLAND, 0));
        let apres = azote(&mut srv);
        assert!((3.0..8.0).contains(&(apres[0] - avant[0])) && (40.0..55.0).contains(&(apres[1] - avant[1])), "{avant:?} {apres:?}");
        (0..3).for_each(|_| assert!(srv.farm_use(1, champ, champ, FARMLAND, 0)));
        assert_eq!(srv.clients[&1].inv[0].map(|s| s.n), Some(DOSES - 1), "la terre en a assez");
        // Casse, il s'oublie.
        srv.compost_to(p, 7);
        srv.world.set(p, AIR, 0);
        mur_ou_rien(&mut srv);
        assert!(srv.world.composts.is_empty());
        // Sans la regle, vingt ticks.
        let (mut srv, p, _rx) = bac(false);
        srv.compost_to(p, 7);
        srv.run_updates(20);
        assert_eq!((srv.world.get(p), srv.doses_du_compost(p)), (Some((COMPOSTER, 8)), 1));
    }
    fn mur_ou_rien(srv: &mut Server) {
        srv.tick = 11;
        srv.tick_composts();
    }
}
