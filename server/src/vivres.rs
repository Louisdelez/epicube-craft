//! Les vivres et leur prix (fiche S8).
//!
//! - **Ce qui se garde** : chaque jour du monde, une pile perd sa part de ce qui se gate a la temperature du lieu
//!   (`shared::aliments::duree`, d'apres `science::vivant::conserve`). Une cave garde mieux qu'un grenier d'ete ; un coffre contre
//!   de la glace ou de la neige reste a deux degres ; dehors par grand gel, rien ne bouge. Approximation : une pile n'a pas de
//!   date ; chaque piece a, chaque jour, la meme chance de se perdre, et c'est la duree moyenne qui est vraie.
//! - **Le prix du grain** : les recoltes des cinq dernieres annees de ce lieu, au regard des dix d'avant, vecues par la vraie plante sous le vrai ciel de
//!   ces annees-la, font monter ou baisser ce que les villages en demandent (la loi de King, voir
//!   `science::vivant::societe::Marche`).
use crate::*;
use shared::science::vivant::plante::{self, Plante};
use shared::science::vivant::societe::BLE;
use shared::science::vivant::sol::{Sol, FUMIER};
use glam::DVec3 as Vec3;
use shared::items::Slot;
use shared::usa::dits::dit;

/// Au plus tant de jours d'absence rattrapes d'un coup.
const ABSENCE: u64 = 60;
/// Mille ans de jours : les annees d'avant le monde ont la meme saison que les siennes.
const MILLE_ANS: u64 = 365_250;
/// Ce qu'un village garde au grenier (en annees de pain), et les bornes d'un prix.
const GRENIER: f64 = 0.3;
const BORNES: (f64, f64) = (0.4, 4.0);

/// Ce qu'une pile perd en `jours` a `t` degres : combien de pieces, tirees une a une.
fn perdus(rng: &mut shared::util::Rng, s: &Stack, t: f64, jours: f64) -> u8 {
    let d = shared::aliments::duree(s.id, t);
    if !d.is_finite() {
        return 0;
    }
    let part = 1.0 - (-jours / d).exp();
    (0..s.n).filter(|_| rng.chance(part)).count() as u8
}

/// Passe `jours` sur ces cases ; rend ce qui s'est perdu.
fn gater(rng: &mut shared::util::Rng, cases: &mut [Slot], t: f64, jours: f64) -> Vec<(shared::items::Id, u8)> {
    let mut perte = Vec::new();
    for c in cases.iter_mut() {
        let Some(s) = c else { continue };
        let n = perdus(rng, s, t, jours);
        if n == 0 {
            continue;
        }
        perte.push((s.id, n));
        let viande = [items::RAW_MEAT, items::RAW_USAGI, items::RAW_MUTTON, items::RAW_BIRD].contains(&s.id);
        if s.id == items::MILK_BUCKET {
            // Le lait tourne ; le seau reste.
            *c = Some(Stack::new(items::BUCKET, 1));
        } else if s.n <= n {
            *c = viande.then(|| Stack::new(items::ROTTEN, n));
        } else {
            s.n -= n;
        }
    }
    perte
}

impl Server {
    /// La temperature moyenne du jour en ce lieu : au fond d'une cave, celle de l'annee ; dans une maison, a mi-chemin de
    /// dix-huit degres l'hiver ; contre de la glace ou de la neige, deux degres au plus.
    pub(crate) fn fraicheur(&self, p: [i32; 3]) -> f64 {
        let glace = [[0, -1, 0], [0, 1, 0], [1, 0, 0], [-1, 0, 0], [0, 0, 1], [0, 0, -1]].iter().any(|d| {
            let b = self.world.get([p[0] + d[0], p[1] + d[1], p[2] + d[2]]).map_or(blocks::AIR, |x| x.0);
            [blocks::ICE, blocks::SNOW_BLOCK, shared::kori::ASSHUKU, shared::kori::AOGORI].contains(&b)
        });
        let degres = |(_, haut, n): (f64, f64, shared::planete::air::Normales)| n.degres as f64 - shared::planete::air::GRADIENT as f64 * haut;
        let haut = [p[0], p[1] + 1, p[2]];
        let mut t = if !self.sous_un_toit(p) {
            degres(self.normales_le(p, self.day))
        } else if self.light_levels(haut, true, 0).0 == 0 {
            (0..12).map(|k| degres(self.climat_le(p, self.day + 30 * k))).sum::<f64>() / 12.0
        } else {
            let t = degres(self.normales_le(p, self.day));
            t + 0.5 * (18.0 - t).max(0.0)
        };
        if glace {
            t = t.min(2.0);
        }
        t
    }

    /// Une fois par jour du monde : les coffres charges et les sacs des joueurs.
    pub(crate) fn tick_vivres(&mut self) {
        if self.tick % TPS as u64 != 17 {
            return;
        }
        let avant = self.world.jour_vivres.replace(self.day).unwrap_or(self.day);
        let jours = self.day.saturating_sub(avant).min(ABSENCE) as f64;
        if jours == 0.0 || !self.game.on(shared::gamerules::VIVRES_PERISSABLES) || shared::terre::fige(self.dim) {
            return;
        }
        let mut pertes: Vec<([i32; 3], Vec<(shared::items::Id, u8)>)> = Vec::new();
        let ici: Vec<[i32; 3]> = self.world.chests.iter().filter(|(p, c)| self.world.chunks.contains_key(&(p[0].div_euclid(16), p[2].div_euclid(16))) && c.iter().flatten().any(|s| shared::aliments::garde(s.id).is_some())).map(|(p, _)| *p).collect();
        for p in ici {
            let t = self.fraicheur(p);
            if let Some(cases) = self.world.chests.get_mut(&p) {
                let l = gater(&mut self.rng, cases, t, jours);
                if !l.is_empty() {
                    pertes.push((p, l));
                }
            }
        }
        let joueurs: Vec<u32> = self.clients.iter().filter(|(_, c)| c.ready && !c.dead && c.dim == self.dim && !shared::rules::invulnerable(c.mode)).map(|(id, _)| *id).collect();
        for id in joueurs {
            let pos = Vec3::from(self.clients[&id].pos);
            let p = [pos.x.floor() as i32, pos.y.floor() as i32, pos.z.floor() as i32];
            let t = self.fraicheur(p);
            let c = self.clients.get_mut(&id).unwrap();
            let mut l = gater(&mut self.rng, &mut c.inv, t, jours);
            if !l.is_empty() {
                c.inv_dirty = true;
            }
            // Les coffres de la maison, a seize blocs : il sent ce qui s'y perd.
            for (q, m) in &pertes {
                if (Vec3::new(q[0] as f64, q[1] as f64, q[2] as f64) - pos).length() < 16.0 {
                    l.extend(m.iter().copied());
                }
            }
            let mut tout: Vec<(shared::items::Id, u32)> = Vec::new();
            for (i, n) in l {
                match tout.iter_mut().find(|x| x.0 == i) {
                    Some(x) => x.1 += n as u32,
                    None => tout.push((i, n as u32)),
                }
            }
            tout.sort_by_key(|x| std::cmp::Reverse(x.1));
            for (i, n) in tout.into_iter().take(3) {
                self.info(id, &dit("Gâté : {} × {}", &[&n.to_string(), &items::name(i)]));
            }
        }
    }

    /// Ce que vaut le grain ici cette annee, au regard d'une annee ordinaire (1).
    pub(crate) fn cours_du_grain(&mut self, p: [i32; 3]) -> f64 {
        if !self.vrai_vivant() {
            return 1.0;
        }
        let an = self.day / 365;
        let cle = (self.dim, p[0].div_euclid(1024), p[2].div_euclid(1024), an);
        if let Some(x) = self.cours.get(&cle) {
            return *x;
        }
        let prix = self.annees_de_grain(p, an);
        self.cours.retain(|k, _| k.3 + 1 >= an);
        self.cours.insert(cle, prix);
        prix
    }

    /// Cinq annees de ble au village, semees a la bonne saison : le prix de la derniere.
    fn annees_de_grain(&self, p: [i32; 3], an: u64) -> f64 {
        let (sorte, organique, ph) = shared::vivant_jeu::terre_sous(blocks::DIRT, self.precip_moyenne(p));
        let culture = terroir::culture_de(shared::apport::BLE).expect("le ble pousse");
        let recolte = |semis: u64| {
            let mut sol = Sol::neuf(sorte, organique);
            sol.ph = ph;
            // Le village fume ses champs : trois kilos au metre carre (trente tonnes a l'hectare).
            sol.apporter(&FUMIER, 3.0);
            let mut q = Plante::semee(culture);
            for k in 0..220 {
                let (j, et0) = self.journee_le(p, semis + k);
                q.vivre(&mut sol, &j, &plante::Autour { co2: plante::CO2, abeilles: 1.0, et0 });
                if q.mure() || q.morte.is_some() {
                    break;
                }
            }
            if q.mure() { q.recolte } else { 0.0 }
        };
        let base = an * 365 + MILLE_ANS - 5 * 365;
        // Le paysan connait sa saison, et ce qu'est une annee ordinaire : les dix annees d'avant.
        let ordinaire = |s: u64| (1..=10u64).map(|a| recolte(base - 365 * a + 91 * s)).sum::<f64>() / 10.0;
        let (semis, moyenne) = (0..4u64).map(|s| (s, ordinaire(s))).max_by(|a, b| a.1.total_cmp(&b.1)).unwrap();
        if moyenne < 50.0 {
            // Rien ne pousse ici : tout le grain vient de loin.
            return 2.0;
        }
        let mut m = shared::science::vivant::societe::Marche { stock: 0.5 * GRENIER, ..BLE };
        (0..5u64).map(|a| m.annee(recolte(base + 365 * a + 91 * semis) / moyenne, GRENIER)).last().unwrap().clamp(BORNES.0, BORNES.1)
    }
}

#[cfg(test)]
mod essai {
    use super::*;

    fn monde() -> Server {
        let mut srv = Server::new(5, None);
        srv.enter(shared::terre::SUISSE);
        srv.spawning = false;
        srv.world.ensure((0, 0));
        srv
    }

    /// Un coffre d'ete, le meme contre de la glace : la viande s'y perd en un ou deux jours, ou s'y garde une semaine ; le grain et
    /// le miel ne bougent pas ; le seau du lait tourne reste.
    #[test]
    fn la_cave_et_la_glace() {
        let reste = |glace: bool| {
            let mut srv = monde();
            // (Un jour de juillet, au ras du sol.)
            srv.day = (0..365).max_by(|a, b| srv.journee_le([4, 240, 4], *a).0.t.total_cmp(&srv.journee_le([4, 240, 4], *b).0.t)).unwrap();
            for x in 3..=5 {
                for y in 240..244 {
                    srv.world.set([x, y, 4], blocks::AIR, 0);
                }
            }
            if glace {
                srv.world.set([4, 239, 4], blocks::ICE, 0);
            } else {
                srv.world.set([4, 239, 4], blocks::STONE, 0);
            }
            let p = [4, 240, 4];
            let mut cases: Vec<Slot> = vec![None; 27];
            cases[0] = Some(Stack::new(items::RAW_MEAT, 60));
            cases[1] = Some(Stack::new(items::WHEAT_ITEM, 60));
            cases[2] = Some(Stack::new(items::HACHIMITSU, 9));
            cases[3] = Some(Stack::new(items::MILK_BUCKET, 1));
            srv.world.chests.insert(p, cases);
            srv.tick = 17;
            srv.tick_vivres();
            srv.day += 3;
            srv.tick_vivres();
            let c = &srv.world.chests[&p];
            let n = |i: shared::items::Id| c.iter().flatten().filter(|s| s.id == i).map(|s| s.n as u32).sum::<u32>();
            println!("glace {glace} : {:.1} degres, viande {}, lait {}", srv.fraicheur(p), n(items::RAW_MEAT), n(items::MILK_BUCKET));
            assert_eq!((n(items::WHEAT_ITEM), n(items::HACHIMITSU)), (60, 9));
            assert_eq!(n(items::MILK_BUCKET) + n(items::BUCKET), 1);
            n(items::RAW_MEAT)
        };
        let (ete, glaciere) = (reste(false), reste(true));
        assert!(ete < 25 && glaciere > 30, "{ete} et {glaciere}");
    }

    /// Le sac d'un joueur se gate aussi, et on le lui dit ; en creatif, ou la regle eteinte, rien.
    #[test]
    fn le_sac() {
        for (mode, regle, perd) in [(shared::rules::SURVIVAL, 1, true), (shared::rules::CREATIVE, 1, false), (shared::rules::SURVIVAL, 0, false)] {
            let mut srv = monde();
            srv.game.0[shared::gamerules::VIVRES_PERISSABLES] = regle;
            let (tx, rx) = mpsc::channel();
            let mut c = Client::new(tx, [4.5, 100.0, 4.5]);
            (c.ready, c.dim, c.mode) = (true, srv.dim, mode);
            c.inv = [None; 36];
            c.inv[3] = Some(Stack::new(items::RAW_FISH, 40));
            srv.clients.insert(1, c);
            srv.tick = 17;
            srv.tick_vivres();
            srv.day += 12;
            srv.tick_vivres();
            let n = srv.clients[&1].inv[3].map_or(0, |s| s.n);
            assert_eq!(n < 40, perd, "{n}");
            let dit = rx.try_iter().filter(|m| matches!(m, ServerMsg::Info { text } if text.contains("Gâté"))).count();
            assert_eq!(dit > 0, perd);
        }
    }

    /// Le grain vaut autour de un, d'annee en annee ; une mauvaise recolte le rencherit, et le pain avec lui.
    #[test]
    fn le_prix_du_grain() {
        let mut prix = Vec::new();
        for d in [shared::terre::JAPON, shared::terre::SUISSE, shared::terre::USA] {
            let mut srv = Server::new(5, None);
            (srv.dim, srv.world.dim) = (d, d);
            let debut = Instant::now();
            let l: Vec<f64> = (0..8).map(|an| { srv.day = 365 * an; srv.cours_du_grain([0, 70, 0]) }).collect();
            println!("cours du grain, monde {d}, huit annees : {l:.2?} ({:.0} ms chacune)", debut.elapsed().as_secs_f64() * 1000.0 / 8.0);
            // La pluie d'une annee varie d'environ un sixieme autour de sa moyenne.
            let pluies: Vec<f64> = (0..60).map(|a| (0..365).map(|k| srv.journee_le([0, 70, 0], 365 * a + k).0.pluie).sum::<f64>()).collect();
            let m = pluies.iter().sum::<f64>() / 60.0;
            let e = (pluies.iter().map(|p| (p - m).powi(2)).sum::<f64>() / 60.0).sqrt() / m;
            println!("   pluie {m:.0} mm, a {:.0} % pres ; la normale {:.0}", 100.0 * e, srv.precip_moyenne([0, 70, 0]));
            assert!((0.10..0.25).contains(&e) && (m / srv.precip_moyenne([0, 70, 0]) - 1.0).abs() < 0.12);
            prix.extend(l);
        }
        assert!(prix.iter().all(|p| (BORNES.0..=BORNES.1).contains(p)));
        let (bas, haut) = (prix.iter().copied().fold(9.0, f64::min), prix.iter().copied().fold(0.0, f64::max));
        assert!(bas < 1.05 && haut > bas * 1.03, "les annees ne se valent pas : {bas} a {haut}");
        let o = |a, b| shared::trade::Offer { cost: a, cost2: None, out: b, uses: 0, max_uses: 16, xp: 1, mult: 0.05, demand: 0 };
        let (ble, pain) = (o(Stack::new(items::WHEAT_ITEM, 20), Stack::new(items::KOBAN, 1)), o(Stack::new(items::KOBAN, 2), Stack::new(items::BREAD, 6)));
        assert_eq!((ble.price_au_cours(0, 0, 2.0), pain.price_au_cours(0, 0, 2.0)), (10, 4));
        assert_eq!((ble.price_au_cours(0, 0, 1.0), pain.price_au_cours(0, 0, 1.0)), (20, 2));
    }
}
