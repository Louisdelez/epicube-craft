//! Les naissances sur la vraie Terre (lot J1 de `docs/plan-terre/07-jeu-et-service.md`) : les betes de chaque region
//! (`shared::planete::faune`) naissent autour de chaque joueur, sur le sol, dans l'eau et dans l'air.
//!
//! - Aucun monstre : la Terre n'a que ses betes.
//! - Chaque joueur a autour de lui un nombre de betes a ne pas depasser, moindre dans les deserts et sur les glaces ;
//!   deux joueurs voisins partagent les leurs.
//! - Une bete de passage, que personne n'a nourrie, nommee, attachee ni montee, s'en va loin de tous et ne s'enregistre pas :
//!   la sauvegarde ne garde que ce que les joueurs ont fait.
use super::*;
use shared::blocks::*;
use shared::mobs as mk;
use shared::planete::especes::{self, Vie};
use shared::planete::faune::{self, Naissance};
use shared::planete::{globe, milieu as m, neige, source};

/// Une fois par seconde pour chaque joueur, pas tous au meme tick.
const TOUR: u64 = 20;
/// Ou elles naissent, en blocs autour du joueur ; et passe combien elles s'en vont.
const PRES: f64 = 36.0;
const LOIN: f64 = 104.0;
const PARTIE: f64 = 160.0;
/// Les betes de chacun : sur la terre, dans l'eau, les poissons, dans l'air.
const PLAFONDS: [usize; 4] = [22, 10, 18, 12];

/// Ce qu'est une bete pour les plafonds.
fn sorte(e: shared::mobs::Espece) -> usize {
    let base = mk::base(e);
    if mk::is_fish(base) {
        2
    } else if faune::en_l_air(e) {
        3
    } else if mk::aquatic(base) || shared::usa::faune::nageuse(e) {
        1
    } else {
        0
    }
}

/// La part des betes d'un pays plein que nourrit ce milieu.
fn part(milieu: m::Milieu) -> f64 {
    match milieu {
        m::GLACES | m::SAHARA | m::ATACAMA => 0.4,
        m::KALAHARI | m::OUTBACK | m::SONORA | m::GOBI | m::GRAND_BASSIN | m::PUNA | m::TIBET | m::TOUNDRA | m::MER_POLAIRE => 0.65,
        _ => 1.0,
    }
}

impl Server {
    /// Fait-il jour ici ? Sur la Terre, le soleil est leve ou non selon le lieu ; ailleurs, l'heure est la meme partout.
    pub(crate) fn jour_en(&self, p: Vec3) -> bool {
        if shared::terre::globe(self.dim) {
            self.ciel_terre().hauteur(globe::direction(p.x, p.z)) > 0.0
        } else {
            self.is_day()
        }
    }

    /// Les naissances et les departs de la Terre, a chaque tick.
    pub(crate) fn naissances_de_la_terre(&mut self) {
        self.world.new_chunks.clear();
        let permis = self.spawning && self.game.on(shared::gamerules::SPAWN_MOBS);
        let dim = self.dim;
        let joueurs: Vec<(u32, Vec3, Vec3)> = self.clients.iter().filter(|(_, c)| c.ready && !c.dead && c.dim == dim).map(|(id, c)| (*id, Vec3::from(c.pos), Vec3::new(c.yaw.sin(), 0.0, c.yaw.cos()))).collect();
        if self.tick % TOUR == 0 {
            self.departs(&joueurs.iter().map(|j| globe::monde(j.1)).collect::<Vec<_>>());
        }
        if !permis {
            return;
        }
        for (id, p, regard) in joueurs {
            if (self.tick + id as u64) % TOUR != 0 || globe::au_coeur(p.z) || self.clients.get(&id).is_some_and(|c| c.mode == shared::rules::SPECTATOR) {
                continue;
            }
            self.naissances_autour(p, regard);
        }
    }

    /// Le froid ou la saison cachent-ils cette bete en `p` ? Elle est engourdie, elle dort, ou elle est partie au midi.
    pub(crate) fn se_cache(&self, e: shared::mobs::Espece, p: [i32; 3]) -> bool {
        faune::s_engourdit(e).is_some_and(|t| self.temps_terre(p).degres < t)
            || faune::fuit_l_hiver(e).is_some_and(|t| {
                let (lat, lon) = globe::latlon_de(p[0] as f64 + 0.5, p[2] as f64 + 0.5);
                neige::Annee::en(lat, lon).degres(p[1] as f64, neige::pas(self.ciel_terre().jd)) < t as f64
            })
    }

    /// Celles que personne n'a gardees s'en vont, loin de tous ; et quand le froid vient, celles qu'il cache, a l'ecart des joueurs.
    pub(crate) fn departs(&mut self, joueurs: &[Vec3]) {
        let tour = self.tick / TOUR;
        let cachees: Vec<u32> = self.mobs.iter().filter(|b| b.am.passage && (tour + b.id as u64) % 16 == 0 && self.se_cache(b.espece(), b.pos.to_array().map(|v| v.floor() as i32))).map(|b| b.id).collect();
        for b in self.mobs.iter_mut().filter(|b| b.am.passage) {
            if b.pet.kept || b.name.is_some() || b.leash.to.is_some() || b.seat.is_some() || b.love > 0.0 || !b.ride.seats.is_empty() {
                b.am.passage = false;
                continue;
            }
            let w = globe::monde(b.pos);
            let loin = if cachees.contains(&b.id) { PRES } else { PARTIE };
            if joueurs.iter().all(|j| j.distance(w) > loin) {
                b.dead = true;
            }
        }
    }

    fn naissances_autour(&mut self, p: Vec3, regard: Vec3) {
        let ici = source::milieu_de(p.x.floor() as i32, p.z.floor() as i32);
        let mut vues = [0usize; 4];
        let moi = globe::monde(p);
        // Les gens d'un village ne prennent pas la place des betes.
        let gens = |e: shared::mobs::Espece| e == shared::mobs::VILLAGER || shared::betes::habitant(e);
        for b in self.mobs.iter().filter(|b| !b.dead && !b.pet.kept && !gens(b.espece())) {
            if (b.pos - p).length_squared() < 128.0 * 128.0 || globe::piece(b.pos) != globe::piece(p) && globe::monde(b.pos).distance(moi) < 128.0 {
                vues[sorte(b.espece())] += 1;
            }
        }
        for (k, plafond) in PLAFONDS.into_iter().enumerate() {
            let plafond = ((plafond as f64 * part(ici)).round() as usize).max(1);
            if vues[k] >= plafond {
                continue;
            }
            // Quelques essais : beaucoup de places sont dans l'eau, sous un arbre ou hors de ce qui est charge.
            for _ in 0..6 {
                let a = self.rng.d() * std::f64::consts::TAU;
                let d = PRES + (LOIN - PRES) * self.rng.d().sqrt();
                let dir = Vec3::new(a.sin(), 0.0, a.cos());
                // Pas sous les yeux du joueur, sauf de loin.
                if d < 72.0 && dir.dot(regard) > 0.45 {
                    continue;
                }
                let (x, z) = ((p.x + dir.x * d).floor() as i32, (p.z + dir.z * d).floor() as i32);
                if self.groupe(k, x, z, plafond - vues[k], p) > 0 {
                    break;
                }
            }
        }
    }

    /// Un groupe de cette sorte en (x, z), si l'endroit s'y prete. Renvoie combien sont nees.
    fn groupe(&mut self, sorte: usize, x: i32, z: i32, reste: usize, joueur: Vec3) -> usize {
        let Some(haut) = self.world.column_find(x, z, |b, _| b != AIR) else { return 0 };
        // Le joueur est dans une grotte, ou tres haut : ce qui vit a la surface n'est pas autour de lui.
        if (haut as f64 - joueur.y).abs() > 120.0 {
            return 0;
        }
        let eau = self.world.get([x, haut, z]).is_some_and(|(b, _)| b == WATER);
        if eau != (sorte == 1 || sorte == 2) && sorte != 3 {
            return 0;
        }
        let milieu = source::milieu_de(x, z);
        let (lat, lon) = globe::latlon_de(x as f64 + 0.5, z as f64 + 0.5);
        if sorte == 3 {
            return self.volent(x, haut, z, milieu, lat, lon, reste, joueur);
        }
        let liste = if sorte == 0 {
            // Les betes du rivage, au bord d'un lac comme de la mer.
            let rive = (0..8).any(|k| {
                let a = k as f64 * std::f64::consts::FRAC_PI_4;
                let (bx, bz) = (x + (a.cos() * 9.0) as i32, z + (a.sin() * 9.0) as i32);
                self.world.column_find(bx, bz, |b, _| b != AIR).is_some_and(|y| self.world.get([bx, y, bz]).is_some_and(|(b, _)| b == WATER))
            });
            // Une fois sur deux, une des vraies especes d'ici que le jeu n'a pas a son nom.
            let especes = if self.rng.chance(0.5) && milieu != m::GLACES { especes::naissances(lat, lon, Vie::Sol, false) } else { Default::default() };
            if especes.is_empty() { faune::betes_du_lieu(milieu, lat, lon, haut, rive) } else { especes.to_vec() }
        } else {
            self.dans_l_eau(if sorte == 1 { Vie::Eau } else { Vie::Poisson }, x, haut, z)
        };
        let Some((e, _, min, max)) = self.tire(&liste) else { return 0 };
        // La chasse a pu vider la region (voir `gibier`) ; l'hiver en cache.
        if !self.gibier_nait(e, x as f64, z as f64) || self.se_cache(e, [x, haut, z]) {
            return 0;
        }
        let n = (min + self.rng.range(0, (max - min + 1) as i32) as u32).min(reste.max(min as usize) as u32);
        let (mut nees, mut robe) = (0, None);
        for k in 0..n * 3 {
            if nees >= n as usize {
                break;
            }
            let ecart = if k == 0 { 0 } else { 2 + k as i32 / 2 };
            let (px, pz) = (x + self.rng.range(-ecart, ecart + 1), z + self.rng.range(-ecart, ecart + 1));
            let place = if sorte == 0 { self.place_au_sol(e, px, pz, haut) } else { self.place_dans_l_eau(e, px, pz, haut) };
            let Some(pos) = place else { continue };
            let petite = nees > 1 && sorte == 0 && self.rng.range(0, 8) == 0;
            self.nait(e, pos, petite, &mut robe);
            nees += 1;
        }
        nees
    }

    /// Ce qui vit dans l'eau de cette colonne : les nageuses, ou les poissons. Une fois sur deux, une des vraies especes d'ici que le jeu
    /// n'a pas a son nom.
    fn dans_l_eau(&mut self, v: Vie, x: i32, haut: i32, z: i32) -> Vec<Naissance> {
        let (lat, lon) = globe::latlon_de(x as f64 + 0.5, z as f64 + 0.5);
        let especes = if self.rng.chance(0.6) { especes::naissances(lat, lon, v, haut <= 0) } else { Default::default() };
        if !especes.is_empty() {
            return especes.to_vec();
        }
        let (nageuses, poissons) = faune::eaux_de(source::milieu_de(x, z), lat, lon, haut <= 0);
        if v == Vie::Eau { nageuses } else { poissons }
    }

    /// Un des poissons de cette eau, d'autant plus souvent qu'on l'y voit.
    pub(crate) fn poisson_du_lieu(&mut self, x: i32, haut: i32, z: i32) -> Option<shared::mobs::Espece> {
        let liste = self.dans_l_eau(Vie::Poisson, x, haut, z);
        self.tire(&liste).map(|n| n.0)
    }

    fn tire(&mut self, liste: &[Naissance]) -> Option<Naissance> {
        let total: u32 = liste.iter().map(|n| n.1).sum();
        let mut roule = (total > 0).then(|| self.rng.range(0, total as i32) as u32)?;
        liste.iter().find(|n| {
            let la = roule < n.1;
            roule = roule.wrapping_sub(if la { 0 } else { n.1 });
            la
        }).copied()
    }

    pub(crate) fn nait(&mut self, e: shared::mobs::Espece, pos: Vec3, petite: bool, robe: &mut Option<u16>) {
        let id = self.next_drop;
        self.spawn_mob(e, pos, if petite { -mk::BABY_TIME } else { 0.0 }, mk::max_hp(e));
        if let Some(b) = self.mobs.iter_mut().rev().find(|b| b.id == id) {
            b.am.passage = true;
            b.yaw = self.rng.d() * std::f64::consts::TAU;
            if b.kind == mk::NETTAIGYO {
                b.swim.robe = *robe.get_or_insert(b.swim.robe);
            }
        }
    }

    /// Debout sur le sol, pas plus de trois blocs plus haut ou plus bas que les siens.
    fn place_au_sol(&self, e: shared::mobs::Espece, x: i32, z: i32, haut: i32) -> Option<Vec3> {
        let mut sol = self.top_solid(x, z)?;
        let (mut b, _) = self.world.get([x, sol, z])?;
        let mut y = sol as f64 + 1.0;
        if b == SNOW_LAYER {
            sol -= 1;
            b = SNOW_BLOCK;
        } else if self.world.get([x, sol + 1, z]).is_some_and(|(n, _)| n == SNOW_LAYER) {
            // Une couche de neige qu'on traverse : elle se tient dessus.
            y += 0.13;
            b = SNOW_BLOCK;
        }
        if (sol - haut).abs() > 3 || !ou_marcher(e, b) || self.world.get([x, sol + 1, z]).is_some_and(|(n, _)| shared::liquide::liquide(n)) {
            return None;
        }
        let pos = Vec3::new(x as f64 + 0.5, y, z as f64 + 0.5);
        self.tient_la(e, pos).then_some(pos)
    }

    fn tient_la(&self, e: shared::mobs::Espece, pos: Vec3) -> bool {
        let (hw, h) = mk::size(e);
        !shared::physics::d::overlaps(&self.world, pos, hw, h)
    }

    /// Entre le fond et la surface ; une baleine veut dix blocs d'eau sous elle et autour.
    fn place_dans_l_eau(&mut self, e: shared::mobs::Espece, x: i32, z: i32, haut: i32) -> Option<Vec3> {
        let eau = |s: &Self, x: i32, y: i32, z: i32| s.world.get([x, y, z]).is_some_and(|(b, _)| b == WATER);
        let fond = (0..14).take_while(|k| eau(self, x, haut - k, z)).count() as i32;
        let (_, h) = mk::size(e);
        if (fond as f64) < h.max(2.0) {
            return None;
        }
        if faune::geante(e) && (fond < 10 || !(-9..=9).step_by(3).all(|d| eau(self, x + d, haut - 8, z) && eau(self, x, haut - 8, z + d))) {
            return None;
        }
        let y = haut + 1 - (h.ceil() as i32) - self.rng.range(0, (fond - h.ceil() as i32 + 1).max(1));
        let pos = Vec3::new(x as f64 + 0.5, y as f64, z as f64 + 0.5);
        (eau(self, x, y, z) && self.tient_la(e, pos)).then_some(pos)
    }

    #[allow(clippy::too_many_arguments)]
    fn volent(&mut self, x: i32, haut: i32, z: i32, milieu: m::Milieu, lat: f64, lon: f64, reste: usize, joueur: Vec3) -> usize {
        if self.temps_terre([x, haut, z]).pluie {
            return 0;
        }
        let jour = self.jour_en(joueur);
        let mut nees = 0;
        let mut volantes = faune::volantes_de(milieu, lat, lon, jour);
        // Et une des vraies especes d'ici.
        let mer = shared::planete::contrees::CONTREES[(milieu as usize).min(m::MILIEUX - 1)].mer;
        if self.rng.chance(0.3) {
            if let Some(n) = self.tire(&especes::naissances(lat, lon, if jour { Vie::Jour } else { Vie::Nuit }, mer)) {
                volantes.push((n.0, 1.0, n.3 as i32, faune::vol(n.0)));
            }
        }
        for (e, part, groupe, monte) in volantes {
            if !self.rng.chance(part) || self.se_cache(e, [x, haut, z]) {
                continue;
            }
            for _ in 0..(1 + self.rng.range(0, groupe)).min(reste as i32) {
                let pos = Vec3::new(x as f64 + 0.5 + self.rng.d() * 8.0 - 4.0, haut as f64 + 1.0 + monte * (0.6 + self.rng.d() * 0.6), z as f64 + 0.5 + self.rng.d() * 8.0 - 4.0);
                if self.fits(e, pos) {
                    self.nait(e, pos, false, &mut None);
                    nees += 1;
                }
            }
        }
        nees
    }
}

/// Le sol ou elle nait : partout ou le jeu la fait deja naitre, et sur tout sol nu de sa region.
fn ou_marcher(e: shared::mobs::Espece, b: B) -> bool {
    use shared::planete::contrees::bloc;
    use shared::planete::milieu::Matiere as Ma;
    if crate::naissance::animal_ground(e, b) {
        return true;
    }
    let nu = |l: &[Ma]| l.iter().any(|x| bloc(*x) == b);
    match mk::base(e) {
        mk::RAKUDA => nu(&[Ma::Sable, Ma::SableRouge, Ma::TerreAride, Ma::Gravier, Ma::Herbe]),
        _ => nu(&[Ma::Herbe, Ma::Humus, Ma::Mousse, Ma::Terre, Ma::TerreRouge, Ma::TerreAride, Ma::Tourbe, Ma::Neige, Ma::Glace, Ma::Sable, Ma::SableRouge, Ma::Gravier, Ma::Roche, Ma::Calcaire, Ma::Basalte]),
    }
}
