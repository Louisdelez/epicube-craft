//! Les avalanches cote serveur (lot A13). Ou et quand elles partent se lit dans `shared::suisse::avalanches` : les
//! joueurs le calculent aussi et voient le nuage au meme endroit. Ici, on arrete la coulee a la foret, on casse la
//! neige, les herbes et les feuilles sur son passage, on pose la neige, on emporte joueurs et betes, et l'on ensevelit
//! ceux qu'elle a pris quand elle s'arrete.
use super::*;
use shared::blocks::*;
use shared::suisse::avalanches as av;

/// Une coulee suivie par le serveur.
#[derive(Clone, Debug, Default)]
pub(crate) struct Coulee {
    /// Ou la foret l'arrete, en blocs du depart.
    arret: f64,
    /// Jusqu'ou elle a deja travaille.
    fait: f64,
    /// Les joueurs et les betes qu'elle emporte, et ou elle les a pris.
    pris: Vec<(bool, u32)>,
}

/// Au-dela, personne ne voit la coulee travailler.
const PORTEE: f64 = 192.0;

impl Server {
    /// Un pas des avalanches du monde actif : quatre fois par seconde.
    pub(crate) fn tick_avalanches(&mut self) {
        if !shared::ciel::avalanches(self.dim) || self.tick % 5 != 0 {
            return;
        }
        let g = self.world.graine();
        let ici: Vec<Vec3> = self.clients.values().filter(|c| c.ready && c.dim == self.dim).map(|c| Vec3::from(c.pos)).collect();
        let mut vues: HashMap<u32, av::Avalanche> = HashMap::new();
        for p in &ici {
            for a in av::avalanches(g, p.x, p.z, PORTEE, self.day, self.time, self.echelle()) {
                vues.insert(a.couloir.grain, a);
            }
        }
        // Une coulee finie, ou loin de tous, s'oublie : ceux qu'elle tenait encore sont ensevelis.
        let finies: Vec<u32> = self.coulees.keys().filter(|k| !vues.contains_key(k)).copied().collect();
        for k in finies {
            if let Some(c) = self.coulees.remove(&k) {
                self.ensevelir(&c.pris);
            }
        }
        for (k, a) in vues {
            if !self.coulees.contains_key(&k) {
                let arret = av::arret(&a.couloir, |q| self.foret_de_couloir(q));
                self.coulees.insert(k, Coulee { arret, fait: 0.0, pris: Vec::new() });
                // Le craquement, puis le grondement.
                let [x, y, z] = a.couloir.points[0];
                self.sound([x, y + 1, z], shared::proto::sound::EXPLOSION, 0);
            }
            let c = self.coulees.get(&k).cloned().unwrap_or_default();
            let front = a.front_arrete(c.arret);
            self.couler(k, &a, c.fait, front);
            let arretee = front >= c.arret - 0.01 || front >= a.couloir.longueur() - 0.01;
            if let Some(c) = self.coulees.get_mut(&k) {
                c.fait = front;
            }
            // Arretee : ceux qu'elle porte restent dessous.
            if arretee {
                let pris = self.coulees.get_mut(&k).map(|c| std::mem::take(&mut c.pris)).unwrap_or_default();
                self.ensevelir(&pris);
            }
        }
    }

    /// La foret autour d'un point du trace, en blocs de foret (voir `avalanches::arret`) : un ratelier pese le plus,
    /// puis le bois et le feuillage, au-dessus du sol, au milieu de la coulee et sur ses bords.
    pub(crate) fn foret_de_couloir(&self, q: [i32; 3]) -> f64 {
        let mut bois = 0;
        for (dx, dz) in [(0, 0), (av::LARGEUR / 2, 0), (-av::LARGEUR / 2, 0), (0, av::LARGEUR / 2), (0, -av::LARGEUR / 2)] {
            let (x, z) = (q[0] + dx, q[2] + dz);
            let sol = self.top_solid_any(x, z).unwrap_or(q[1]).min(q[1] + 24);
            for y in (q[1] - 2).max(sol - 12)..=sol {
                match self.world.get([x, y, z]) {
                    Some((b, _)) if b == shared::apport::RATELIER => return av::RATELIER,
                    Some((b, _)) if shared::woods::is_log(b) || blocks::foliage(b) => {
                        bois += 1;
                        break;
                    }
                    _ => {}
                }
            }
        }
        // Trois colonnes boisees sur cinq : le pas est en foret.
        if bois >= 3 {
            av::PAS as f64
        } else {
            0.0
        }
    }

    /// Le front a avance de `de` a `a` : la neige, les herbes et les feuilles partent, la neige se pose, et ce qui est
    /// dans la coulee est emporte vers le bas.
    fn couler(&mut self, k: u32, av_: &av::Avalanche, de: f64, a: f64) {
        let c = av_.couloir.clone();
        let destructrice = self.game.on(shared::gamerules::TEMPETES);
        let mut d = de.max(0.0);
        while d <= a {
            let [x, y, z] = c.point(d);
            for (dx, dz) in (-av::LARGEUR..=av::LARGEUR).flat_map(|dx| (-av::LARGEUR..=av::LARGEUR).map(move |dz| (dx, dz))) {
                if dx * dx + dz * dz > av::LARGEUR * av::LARGEUR {
                    continue;
                }
                let (cx, cz) = (x + dx, z + dz);
                let Some(top) = self.top_solid_any(cx, cz) else { continue };
                if top > y + 12 || top < y - 12 {
                    continue;
                }
                // Du haut vers le bas : ce qui est sauvage part, jusqu'au premier bloc qu'elle ne casse pas.
                let mut sol = top;
                for h in (top - 6..=top).rev() {
                    let Some((b, m)) = self.world.get([cx, h, cz]) else { break };
                    if b == AIR {
                        continue;
                    }
                    if b == SNOW_LAYER || crate::tempete::sauvage(b, m) || destructrice && crate::tempete::fragile(b) {
                        self.world.set([cx, h, cz], AIR, 0);
                        sol = h - 1;
                    } else {
                        sol = h;
                        break;
                    }
                }
                // Puis la neige se pose, sur ce qui la porte.
                let dessus = [cx, sol + 1, cz];
                if self.world.get(dessus) == Some((AIR, 0)) && self.world.get([cx, sol, cz]).is_some_and(|(b, m)| blocks::solid(b, m)) {
                    self.world.set(dessus, SNOW_LAYER, (2 + (dx.abs() + dz.abs() < 2) as u8 * 2).min(7));
                }
            }
            d += 1.0;
        }
        // Ce qui est pres du front est emporte, vers le bas de la pente.
        let [fx, fy, fz] = c.point(a);
        let pente = c.pente(a);
        let pousse = Vec3::new(pente[0] * av::VITESSE * 1.1, 1.5, pente[1] * av::VITESSE * 1.1);
        let pres = |p: Vec3| {
            let (dist, ou) = c.proche(p.x, p.z);
            dist <= av::LARGEUR as f64 + 1.0 && ou <= a + 2.0 && ou >= a - 8.0 && (p.y - fy as f64).abs() < 10.0
        };
        let _ = (fx, fz);
        let joueurs: Vec<u32> = self.clients.iter().filter(|(_, c)| c.ready && !c.dead && c.dim == self.dim && !shared::rules::invulnerable(c.mode) && pres(Vec3::from(c.pos))).map(|(id, _)| *id).collect();
        let betes: Vec<u32> = self.mobs.iter().filter(|m| m.hp > 0.0 && !shared::mobs::vehicle(m.kind) && pres(m.pos)).map(|m| m.id).collect();
        for id in &joueurs {
            if let Some(cl) = self.clients.get_mut(id) {
                cl.send(ServerMsg::Knock { vel: pousse.to_array() });
            }
        }
        for id in &betes {
            if let Some(m) = self.mobs.iter_mut().find(|m| m.id == *id) {
                m.vel = pousse;
            }
        }
        if let Some(co) = self.coulees.get_mut(&k) {
            for p in joueurs.into_iter().map(|id| (true, id)).chain(betes.into_iter().map(|id| (false, id))) {
                if !co.pris.contains(&p) {
                    co.pris.push(p);
                }
            }
        }
    }

    /// La coulee s'arrete sur ceux qu'elle portait : la neige les recouvre jusqu'a la tete. On creuse pour sortir, un
    /// ami creuse, ou un chien les trouve.
    fn ensevelir(&mut self, pris: &[(bool, u32)]) {
        for &(joueur, id) in pris {
            let pos = if joueur {
                self.clients.get(&id).filter(|c| !c.dead && c.dim == self.dim).map(|c| Vec3::from(c.pos))
            } else {
                self.mobs.iter().find(|m| m.id == id && m.hp > 0.0).map(|m| m.pos)
            };
            let Some(p) = pos else { continue };
            let (x, y, z) = (p.x.floor() as i32, p.y.floor() as i32, p.z.floor() as i32);
            for h in [y, y + 1] {
                if self.world.get([x, h, z]).is_some_and(|(b, m)| b == AIR || b == SNOW_LAYER || crate::tempete::sauvage(b, m)) {
                    self.world.set([x, h, z], SNOW_BLOCK, 0);
                }
            }
            if joueur {
                self.info(id, "L'avalanche vous a enseveli : creusez !");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::terre::SUISSE;
    use std::sync::mpsc;

    fn serveur() -> Server {
        let mut srv = Server::new(7, None);
        srv.dim = SUISSE;
        srv.world.dim = SUISSE;
        srv
    }

    fn charger(srv: &mut Server, [x, _, z]: [i32; 3], r: i32) {
        for dz in -r..=r {
            for dx in -r..=r {
                srv.world.ensure(((x >> 4) + dx, (z >> 4) + dz));
            }
        }
    }

    fn joueur(srv: &mut Server, id: u32, pos: [f64; 3]) -> mpsc::Receiver<ServerMsg> {
        let (tx, rx) = mpsc::channel();
        let mut c = Client::new(tx, pos);
        (c.ready, c.dim, c.name, c.account, c.on_ground) = (true, srv.dim, format!("J{id}"), [id as u8; 16], true);
        srv.clients.insert(id, c);
        rx
    }

    /// Un couloir de la Suisse d'essai, et le jour ou sa coulee part.
    fn un_couloir(srv: &Server) -> (std::sync::Arc<av::Couloir>, u64, f64) {
        let g = srv.world.graine();
        let c = av::couloirs_dans(g, -1500, 1900, 1500, 2800).into_iter().max_by_key(|c| c.points.len()).expect("un couloir dans les Hautes Alpes");
        let (jour, t0) = (0..60u64).find_map(|j| av::depart(&c, j).map(|t| (j, t))).unwrap();
        (c, jour, t0)
    }

    /// A13 : une maison de joueur dans le couloir est intacte apres la coulee ; l'herbe et le feuillage sauvage sont
    /// partis, la neige s'est posee, et le joueur qui etait la est enseveli.
    #[test]
    fn la_maison_est_intacte_et_le_joueur_enseveli() {
        let mut srv = serveur();
        let (c, jour, t0) = un_couloir(&srv);
        let milieu = c.point(c.longueur() * 0.5);
        charger(&mut srv, milieu, 4);
        // Le couloir vide de foret, une maison de planches au milieu, un joueur a cote.
        let [x, _, z] = milieu;
        let sol = srv.top_solid_any(x, z).unwrap();
        let planche = shared::woods::planks(shared::woods::EPICEA);
        let mut maison = Vec::new();
        for (a, b, h) in (-1..=1).flat_map(|a| (-1..=1).flat_map(move |b| (1..=3).map(move |h| (a, b, h)))) {
            let p = [x + a, sol + h, z + b];
            srv.world.set(p, planche, 0);
            maison.push(p);
        }
        let herbe = [x + 3, srv.top_solid_any(x + 3, z).unwrap() + 1, z];
        srv.world.set(herbe, TALLGRASS, 0);
        let haut = (srv.top_solid_any(x + 2, z).unwrap() + 1) as f64;
        let _rx = joueur(&mut srv, 1, [x as f64 + 2.5, haut, z as f64 + 0.5]);
        let id = 1;
        srv.day = jour;
        // La coulee, du depart jusqu'a son arret.
        let mut t = t0;
        while t < t0 + (c.longueur() / av::VITESSE + 4.0) / 86_400.0 * srv.echelle() {
            srv.time = t;
            srv.tick = 5 * ((t * 24_000.0) as u64 / 5);
            srv.tick_avalanches();
            t += 0.25 / 86_400.0 * srv.echelle();
        }
        srv.time = t0 + (c.longueur() / av::VITESSE + av::RETOMBEE + 5.0) / 86_400.0 * srv.echelle();
        srv.tick = 5;
        srv.tick_avalanches();
        assert!(maison.iter().all(|p| srv.world.get(*p) == Some((planche, 0))), "la maison a perdu un bloc");
        assert_ne!(srv.world.get(herbe).map(|x| x.0), Some(TALLGRASS), "l'herbe est restee");
        let p = srv.clients[&id].pos;
        let tete = [p[0].floor() as i32, p[1].floor() as i32 + 1, p[2].floor() as i32];
        assert_eq!(srv.world.get(tete).map(|x| x.0), Some(SNOW_BLOCK), "le joueur n'est pas enseveli");
    }

    /// A13 : une foret de vingt blocs, plantee dans le couloir, arrete la coulee avant le bas.
    #[test]
    fn une_foret_de_vingt_blocs_arrete_la_coulee() {
        let mut srv = serveur();
        let (c, _, _) = un_couloir(&srv);
        let a = c.longueur() * 0.3;
        for d in (a as i32..a as i32 + 24).step_by(1) {
            let [x, _, z] = c.point(d as f64);
            charger(&mut srv, [x, 0, z], 1);
            for (dx, dz) in [(0, 0), (2, 0), (-2, 0), (0, 2), (0, -2)] {
                let sol = srv.top_solid_any(x + dx, z + dz).unwrap();
                srv.world.set([x + dx, sol + 1, z + dz], shared::woods::log(shared::woods::EPICEA), 0);
            }
        }
        let arret = av::arret(&c, |q| srv.foret_de_couloir(q));
        assert!(arret >= a - av::PAS as f64 && arret <= a + 24.0, "arret {arret}, foret de {a} a {}", a + 24.0);
        assert!(arret < c.longueur());
    }
}
