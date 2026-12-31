//! Les meules en cave (lot M5 du plan de la Suisse) : leur affinage se compte sur l'horloge du monde (`jour + heure`),
//! pas sur les ticks de leur chunk. Une meule posee loin de tout joueur, dans un chunk qui dort ou dans un pays ou
//! personne n'est, a muri quand on revient : on rattrape le temps passe a la premiere visite.
//!
//! Chaque monde garde ses meules (`World::caves`), dans un petit fichier a cote du sien : une ligne par meule.
//! La regle du fromage (les ages, le sel) est dans `shared::suisse::fromage`.
use super::*;
use shared::apport as ap;
use shared::blocks::B;
use shared::suisse::fromage::{self as fr, Meule};
use std::path::Path;

/// Les meules d'un monde, par case.
pub(crate) type Caves = HashMap<[i32; 3], Meule>;

/// Tous les tant de ticks, on regarde les meules des chunks charges.
const TOUR: u64 = 100;
/// La portee de ce qui chauffe ou eclaire une cave.
const PRES: i32 = 2;

fn fichier(dir: &Path, dim: shared::terre::Terre) -> std::path::PathBuf {
    dir.join(format!("caves_d{dim}.txt"))
}

/// Les meules d'un monde, lues de son fichier.
pub(crate) fn lire(dir: &Path, dim: shared::terre::Terre) -> Caves {
    let lu = crate::disque::lire(&fichier(dir, dim), |octets| {
        let texte = std::str::from_utf8(octets).ok()?;
        let mut v = Caves::new();
        for l in texte.lines().filter(|l| !l.trim().is_empty()) {
            let n: Vec<f64> = l.split_whitespace().map(|x| x.parse().ok()).collect::<Option<_>>()?;
            let [x, y, z, depuis, mur, sel] = n[..] else { return None };
            v.insert([x as i32, y as i32, z as i32], Meule { depuis, mur, sel });
        }
        Some(v)
    });
    match lu {
        crate::disque::Lu::Bon(v) => v,
        _ => Caves::new(),
    }
}

/// Ecrit les meules d'un monde (rien s'il n'en a jamais eu).
pub(crate) fn ecrire(dir: &Path, dim: shared::terre::Terre, caves: &Caves) {
    let chemin = fichier(dir, dim);
    if caves.is_empty() && !chemin.exists() {
        return;
    }
    let mut l: Vec<_> = caves.iter().collect();
    l.sort_by_key(|x| *x.0);
    let texte: String = l.iter().map(|(p, m)| format!("{} {} {} {} {} {}\n", p[0], p[1], p[2], m.depuis, m.mur, m.sel)).collect();
    crate::disque::ecrire_en_gardant_plus_tard(chemin, texte.into_bytes());
}

/// Ce qui chauffe une cave : le feu, la lave, un foyer, un four ou une machine allumes.
fn chaud(b: B, m: u8) -> bool {
    match b {
        blocks::LAVA | blocks::FIRE => true,
        blocks::FURNACE | blocks::SMOKER | blocks::IRORI => m & 1 == 1,
        _ => ap::machine_de(b) && !shared::usa::machines::sans_feu(b) && m & 1 == 1,
    }
}

/// De la pierre : un bloc plein qui se taille a la pioche.
fn pierre(b: B, m: u8) -> bool {
    blocks::solid(b, m) && shared::props::props(b).is_some_and(|p| p.tool == shared::props::T_PIOCHE)
}

impl Server {
    /// L'horloge du monde, en jours.
    fn maintenant(&self) -> f64 {
        self.day as f64 + self.time
    }

    /// Une cave, la ou est cette meule : sombre (un toit plein au-dessus, ni flamme ni lampe tout pres), fraiche (rien
    /// qui chauffe, une contree qui n'est pas brulante, ou bien sous terre), en pierre (posee sur la pierre ou sur son
    /// etagere, avec au moins deux faces de pierre autour).
    pub(crate) fn en_cave(&self, p: [i32; 3]) -> bool {
        let get = |q: [i32; 3]| self.world.get(q).unwrap_or((blocks::AIR, 0));
        let toit = (p[1] + 1..self.world.haut(p[0], p[2])).any(|y| {
            let (b, m) = get([p[0], y, p[2]]);
            blocks::solid(b, m) && blocks::opaque(b)
        });
        if !toit {
            return false;
        }
        let autour = (-PRES..=PRES).flat_map(|x| (-PRES..=PRES).flat_map(move |y| (-PRES..=PRES).map(move |z| [p[0] + x, p[1] + y, p[2] + z])));
        for q in autour {
            let (b, m) = get(q);
            if chaud(b, m) || shared::props::props(b).is_some_and(|x| x.light > 0) || ap::props(b).is_some_and(|x| x.light > 0) {
                return false;
            }
        }
        let mer = self.world.graine().sea();
        if p[1] >= mer - 8 && shared::gen::pays_at(self.world.graine(), p[0], p[2]).temperature() > 1.0 {
            return false;
        }
        let (dessous, dm) = get([p[0], p[1] - 1, p[2]]);
        if dessous != ap::ETAGERE_CAVE && !pierre(dessous, dm) {
            return false;
        }
        let faces = [[1, 0, 0], [-1, 0, 0], [0, 1, 0], [0, -1, 0], [0, 0, 1], [0, 0, -1]];
        faces.iter().filter(|d| {
            let (b, m) = get([p[0] + d[0], p[1] + d[1], p[2] + d[2]]);
            pierre(b, m)
        }).count() >= 2
    }

    /// Les meules qu'on vient de poser commencent leur affinage ; celles qui s'en vont sont oubliees.
    pub(crate) fn suivre_les_meules(&mut self) {
        let maintenant = self.maintenant();
        let vues: Vec<([i32; 3], bool)> = self.world.changes.iter().filter(|c| fr::est_meule(c.1) || self.world.caves.contains_key(&c.0)).map(|c| (c.0, fr::est_meule(c.1))).collect();
        for (p, meule) in vues {
            if !meule {
                self.world.caves.remove(&p);
            } else {
                self.world.caves.entry(p).or_insert_with(|| Meule::posee(maintenant));
            }
        }
    }

    /// Le tour des caves : chaque meule d'un chunk charge rattrape le temps passe, et montre son age.
    pub(crate) fn tick_caves(&mut self) {
        if self.tick % TOUR != 0 || self.world.caves.is_empty() {
            return;
        }
        let maintenant = self.maintenant();
        let cases: Vec<[i32; 3]> = self.world.caves.keys().copied().collect();
        for p in cases {
            self.affiner(p, maintenant);
        }
    }

    /// Une meule rattrape son affinage ; sa meta suit son age et son sel. Rien si son chunk dort.
    fn affiner(&mut self, p: [i32; 3], maintenant: f64) -> Option<(Meule, u8)> {
        let (b, m) = self.world.get(p)?;
        if !fr::est_meule(b) {
            self.world.caves.remove(&p);
            return None;
        }
        let cave = self.en_cave(p);
        let meule = self.world.caves.entry(p).or_insert_with(|| Meule::posee(maintenant));
        meule.avance(maintenant, cave);
        let meule = *meule;
        let neuve = fr::meta(m & 3, meule.age(b), meule.durcie(maintenant));
        if neuve != m {
            self.world.set(p, b, neuve);
        }
        Some((meule, neuve))
    }

    /// On frotte une meule au sel : une semaine d'affinage de plus, et la croute durcie redevient souple.
    pub(crate) fn frotter_au_sel(&mut self, id: u32, pos: [i32; 3]) -> bool {
        let Some(c) = self.clients.get(&id) else { return false };
        let Some(st) = c.inv[c.sel].filter(|s| s.id == ap::SEL) else { return false };
        let creatif = c.mode == shared::rules::CREATIVE;
        let maintenant = self.maintenant();
        if self.affiner(pos, maintenant).is_none() {
            return false;
        }
        if let Some(meule) = self.world.caves.get_mut(&pos) {
            meule.saler(maintenant);
        }
        self.affiner(pos, maintenant);
        if !creatif {
            if let Some(c) = self.clients.get_mut(&id) {
                c.inv[c.sel] = (st.n > 1).then_some(Stack { n: st.n - 1, ..st });
                c.inv_dirty = true;
            }
        }
        self.sound(pos, shared::proto::sound::BLOC, shared::proto::sound::BLOC_COMPOST_COUCHE);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::suisse::fromage::{ages, SEL_TIENT};

    /// Une cave de pierre dans le ciel : un sol, des murs, un toit ; une etagere au milieu.
    fn cave() -> (Server, [i32; 3]) {
        let mut srv = Server::new(7, None);
        for x in -6..=6 {
            for z in -6..=6 {
                srv.world.ensure((x >> 4, z >> 4));
                for y in 299..=304 {
                    let mur = x.abs() == 3 || z.abs() == 3 || y == 299 || y == 304;
                    srv.world.set([x, y, z], if mur { blocks::STONE } else { blocks::AIR }, 0);
                }
            }
        }
        // Dans un coin : deux murs de pierre contre la meule.
        srv.world.set([-2, 300, -2], ap::ETAGERE_CAVE, 0);
        srv.world.changes.clear();
        srv.world.updates.clear();
        (srv, [-2, 301, -2])
    }

    fn poser(srv: &mut Server, p: [i32; 3], b: B) {
        srv.world.set(p, b, 1);
        srv.suivre_les_meules();
        srv.world.changes.clear();
    }

    /// Les jours passent sans personne : on avance l'horloge, puis on revient voir.
    fn jours(srv: &mut Server, n: f64) {
        let t = srv.day as f64 + srv.time + n;
        srv.day = t.floor() as u64;
        srv.time = t.fract();
        srv.tick = TOUR * (srv.tick / TOUR + 1);
        srv.tick_caves();
    }

    fn age(srv: &Server, p: [i32; 3]) -> (u8, bool) {
        let m = srv.world.get(p).unwrap().1;
        (fr::age_de(m), m & fr::DURCIE != 0)
    }

    /// M5 : posee en cave, la meule murit en jours de jeu meme quand personne n'est la ; salee, elle va jusqu'au bout ;
    /// oubliee, elle durcit sans se perdre ; cassee, elle rend le fromage de son age.
    #[test]
    fn la_meule_murit_meme_sans_personne() {
        let (mut srv, p) = cave();
        assert!(srv.en_cave(p), "la cave est une cave");
        let (tx, _rx) = std::sync::mpsc::channel();
        srv.clients.insert(1, Client::new(tx, [0.0, 301.0, 0.0]));
        poser(&mut srv, p, ap::MEULE_ALPAGE);
        assert!(srv.world.caves.contains_key(&p));
        let [jeune, mi_vieille, vieille] = ages(ap::MEULE_ALPAGE);
        // Frottee au sel une fois par semaine, cinq mois durant.
        let affiner = |srv: &mut Server, n: f64| {
            let fin = srv.world.caves[&p].mur + n;
            while srv.world.caves[&p].mur < fin - 1e-6 {
                srv.clients.get_mut(&1).unwrap().inv[0] = Some(Stack::new(ap::SEL, 8));
                assert!(srv.frotter_au_sel(1, p));
                assert!(!age(srv, p).1, "salee, elle n'est plus durcie");
                let reste = fin - srv.world.caves[&p].mur;
                jours(srv, SEL_TIENT.min(reste));
            }
        };
        affiner(&mut srv, jeune);
        assert_eq!(age(&srv, p), (1, false));
        // Le chunk dort (aucun joueur, rien de charge) : le temps passe quand meme, on le rattrape a la visite.
        let chunk = (p[0] >> 4, p[2] >> 4);
        let garde = srv.world.chunks.remove(&chunk).unwrap();
        jours(&mut srv, 3.0);
        srv.world.chunks.insert(chunk, garde);
        jours(&mut srv, 0.0);
        assert!((srv.world.caves[&p].mur - jeune - 3.0).abs() < 0.01);
        affiner(&mut srv, mi_vieille - jeune - 3.0);
        assert_eq!(age(&srv, p), (2, false));
        // Oubliee : durcie, plus d'affinage, mais pas perdue.
        jours(&mut srv, 20.0);
        assert_eq!(age(&srv, p), (2, true));
        // Le sel la reprend : jusqu'a vieille, frottee toutes les semaines.
        affiner(&mut srv, vieille - mi_vieille);
        assert_eq!(age(&srv, p).0, 3);
        assert!(srv.clients[&1].inv[0].unwrap().n < 8, "le sel s'use");
        let (b, m) = srv.world.get(p).unwrap();
        assert_eq!(shared::usa::mines::rend(b, m, &mut shared::util::Rng::new(1), 0)[0].id, ap::ALPAGE_VIEILLE);
        // Cassee, elle est oubliee.
        srv.world.set(p, blocks::AIR, 0);
        srv.suivre_les_meules();
        assert!(srv.world.caves.is_empty());
    }

    /// Hors de la cave, elle ne murit pas : a la lumiere du jour, pres du feu, ou sans pierre autour.
    #[test]
    fn hors_de_la_cave_rien_ne_murit() {
        for gache in 0..3 {
            let (mut srv, p) = cave();
            match gache {
                0 => srv.world.set([p[0], 304, p[2]], blocks::AIR, 0),
                1 => srv.world.set([p[0] + 1, p[1], p[2]], blocks::FIRE, 0),
                _ => srv.world.set([p[0], p[1] - 1, p[2]], blocks::GRASS, 0),
            };
            assert!(!srv.en_cave(p), "cas {gache}");
            poser(&mut srv, p, ap::MEULE_PLAINE);
            jours(&mut srv, 3.0);
            assert_eq!(age(&srv, p), (0, false), "cas {gache}");
        }
        // Et la sauvegarde la garde.
        let d = std::env::temp_dir().join(format!("caves_essai_{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let mut c = Caves::new();
        c.insert([1, -2, 3], Meule { depuis: 1.5, mur: 2.25, sel: 1.0 });
        ecrire(&d, 5, &c);
        assert_eq!(lire(&d, 5), c);
        let _ = std::fs::remove_dir_all(&d);
    }
}
