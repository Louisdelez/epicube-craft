//! Les plantes des USA qui vivent hors des champs (lots T7, V4, V6 et V7) : elles poussent, se cueillent a la main,
//! piquent ; le manoomin se bat dans une barque, la seve de l'erable coule au froid, le kuzu court sur tout.
use super::*;
use shared::apport::{self, *};
use shared::blocks::*;
use shared::planete::{feuillage::{self, Arbres, Port}, globe, neige};
use shared::signal::{self, add, P3};
use shared::temps as vrai;
use shared::usa::{arbres, plantes};
use shared::woods;

/// Le temps qu'une entaille met a redonner de la seve, en ticks.
const SEVE: u64 = 12_000;
/// La hauteur ou un saguaro s'arrete, et celle d'un tronc de Josue.
const SAGUARO_HAUT: i32 = 7;
const JOSUE_HAUT: i32 = 4;

/// Les dix-huit cases ou une tige rampe : les faces et les aretes (elle passe le coin d'un toit).
fn autour() -> impl Iterator<Item = P3> {
    (-1i32..=1).flat_map(|y| (-1i32..=1).flat_map(move |x| (-1i32..=1).map(move |z| [x, y, z]))).filter(|d| (1..=2).contains(&d.iter().map(|v| v.abs()).sum::<i32>()))
}

impl Server {
    /// Ou en sont les arbres et les fruits de ce lieu, ce jour (rien hors de la Terre).
    pub(crate) fn arbres_en(&self, p: P3) -> Option<Arbres> {
        if !shared::terre::globe(self.dim) {
            return None;
        }
        let (lat, lon) = globe::latlon_de(p[0] as f64 + 0.5, p[2] as f64 + 0.5);
        Some(Arbres::en(lat, lon, neige::pas(self.ciel_terre().jd)))
    }

    /// La meta d'un bloc, telle qu'on la voit : un fruit n'est mur qu'a sa saison.
    pub(crate) fn fruit_de_saison(&self, p: P3, b: B, m: u8) -> u8 {
        if !(apport::agee(b) || b == KOKEMOMO) {
            return m;
        }
        self.arbres_en(p).map_or(m, |a| a.fruit(b, m).unwrap_or(0))
    }

    /// Ce que l'on prend en cueillant `b` : une fleur si elle est ouverte ; sinon une touffe d'herbe, ou rien. (Sous un toit, elle a garde
    /// ses fleurs.)
    pub(crate) fn cueilli(&self, p: P3, b: B, m: u8) -> Option<(B, u8)> {
        let arbres = if feuillage::a_sa_saison(b) && self.sky_straight(p) >= 10 { self.arbres_en(p) } else { None };
        match arbres.map_or(Port::Fleurie, |a| a.port(b, m, p)) {
            Port::Fleurie | Port::Buisson => Some((b, m)),
            Port::Touffe | Port::Seche => Some(if shared::kusa::double(b) { (KAYA, m) } else { (TALLGRASS, 0) }),
            Port::Rien => None,
        }
    }

    /// Y a-t-il en `p` une fleur ou boire, ouverte ces jours-ci ?
    pub(crate) fn fleur_ouverte(&self, p: P3) -> bool {
        let Some((b, m)) = self.world.get(p).filter(|x| shared::flowers::bee_food(x.0)) else { return false };
        self.arbres_en(p).is_none_or(|a| a.butine(b, m, p))
    }

    /// Le clic droit sur une de ces plantes, ou avec ce qui s'y rapporte. Vrai s'il a servi.
    pub(crate) fn cueille(&mut self, id: u32, p: P3, place: P3, b: B, m: u8) -> bool {
        let held = self.clients.get(&id).and_then(|c| c.held());
        if apport::agee(b) && m & 3 == plantes::MUR {
            if b == PLANT_MANOOMIN && !self.en_barque(id) {
                self.tell(id, "Le manoomin se récolte depuis une barque : on le courbe, on bat les grains, on ne casse pas la plante.", shared::proto::chat::INFO);
                return true;
            }
            let Some((objet, n, suite)) = plantes::cueillette(b, &mut self.rng) else { return false };
            match suite {
                Some(age) => self.world.set(p, b, age),
                None => self.world.set(p, AIR, 0),
            };
            self.sound(p, shared::proto::sound::BLOC, shared::proto::sound::BLOC_CUEILLETTE);
            self.drop_at_block(p, Stack::new(objet, n));
            return true;
        }
        match held {
            Some(MANOOMIN) => self.seme_manoomin(id, place),
            Some(items::BUCKET) if b == woods::log(woods::ERABLE) => self.entaille(id, p),
            _ => false,
        }
    }

    /// Ce joueur est-il assis dans une barque ?
    fn en_barque(&self, id: u32) -> bool {
        self.clients.get(&id).and_then(|c| c.riding).is_some_and(|v| self.mobs.iter().any(|m| m.id == v && shared::mobs::is_boat(m.kind)))
    }

    /// Les grains jetes dans une eau d'un ou deux blocs de fond : la plante en sort.
    fn seme_manoomin(&mut self, id: u32, place: P3) -> bool {
        if self.block_at(place).0 != WATER {
            return false;
        }
        let Some(h) = (1..=3).find(|h| self.block_at(add(place, [0, *h, 0])).0 != WATER) else { return true };
        let p = add(place, [0, h, 0]);
        let fond = (1..=3).find(|d| self.block_at(add(p, [0, -d, 0])).0 != WATER);
        if self.block_at(p).0 != AIR || fond.is_none() || shared::liquide::hauteur(self.block_at(add(p, [0, -1, 0])).0, self.block_at(add(p, [0, -1, 0])).1) < 0.3 {
            return true;
        }
        if let Some(dit) = self.terre_refuse(p, PLANT_MANOOMIN) {
            self.tell(id, dit, shared::proto::chat::INFO);
            return true;
        }
        self.world.set(p, PLANT_MANOOMIN, 0);
        self.consume_held(id);
        true
    }

    /// Une entaille dans un erable a sucre : un seau de seve, s'il fait froid et si l'arbre vit.
    fn entaille(&mut self, id: u32, p: P3) -> bool {
        let vivant = (0..=12).any(|y| [[0, 0], [1, 0], [-1, 0], [0, 1], [0, -1]].iter().any(|d| self.world.get([p[0] + d[0], p[1] + y, p[2] + d[1]]).is_some_and(|(l, lm)| l == woods::leaves(woods::ERABLE) && lm & woods::LEAF_WILD != 0)));
        if !vivant {
            return false;
        }
        let froid = shared::gen::pays_at(self.world.graine(), p[0], p[2]).temperature() <= 0.55;
        let cle = (self.dim, p[0], p[2]);
        let refus = if !froid {
            Some("La sève ne coule qu'au froid, dans les forêts du Nord.")
        } else if self.seve.get(&cle).is_some_and(|t| self.tick < *t) {
            Some("Cet érable a déjà donné : reviens dans une demi-journée.")
        } else {
            None
        };
        if let Some(dit) = refus {
            self.tell(id, dit, shared::proto::chat::INFO);
            return true;
        }
        self.seve.retain(|_, t| *t > self.tick);
        self.seve.insert(cle, self.tick + SEVE);
        self.consume_held(id);
        let seau = Stack::new(SEAU_SEVE, 1);
        if self.clients.get(&id).is_some_and(|c| c.mode == shared::rules::CREATIVE) {
            return true;
        }
        self.sound(p, shared::proto::sound::BLOC, shared::proto::sound::BLOC_CUEILLETTE);
        self.donner_ou_lacher(id, seau);
        true
    }

    fn donner_ou_lacher(&mut self, id: u32, st: Stack) {
        let Some(c) = self.clients.get_mut(&id) else { return };
        let pos = Vec3::from(c.pos);
        if let Some(case) = c.inv.iter_mut().find(|s| s.is_none()) {
            *case = Some(st);
            c.inv_dirty = true;
        } else {
            self.drop_at_block([pos.x.floor() as i32, pos.y.floor() as i32, pos.z.floor() as i32], st);
        }
    }

    /// Le tick au hasard d'un buisson, d'un fruit, du manoomin, du saguaro, de l'arbre de Josue ou du kuzu.
    pub(crate) fn tick_plante(&mut self, p: P3, b: B, m: u8) {
        match b {
            _ if apport::agee(b) => {
                let v = if m & 3 < plantes::MUR { self.vitesse(p, b) } else { 0.0 };
                let n = if v > 0.0 { self.crans(vrai::age_de_plante(b) / v, 3) as u8 } else { 0 };
                if n > 0 && self.bright(p, 9) {
                    self.world.set(p, b, ((m & 3) + n).min(plantes::MUR));
                }
            }
            SAGUARO => self.grandir(p, m, SAGUARO, vrai::CACTUS / 16.0, 96, Server::saguaro_pousse),
            TETE_JOSUE if self.arrive(vrai::JOSUE) => {
                let dessus = add(p, [0, 1, 0]);
                let tronc = (1..=JOSUE_HAUT).take_while(|d| self.block_at(add(p, [0, -d, 0])).0 == JOSUE).count() as i32;
                if tronc < JOSUE_HAUT && self.block_at(dessus).0 == AIR && self.bright(p, 9) {
                    self.world.set(p, JOSUE, 0);
                    self.world.set(dessus, TETE_JOSUE, 0);
                }
            }
            KUZU_RACINE => {
                for _ in 0..self.crans(vrai::KUZU, 24) {
                    self.kuzu_court(p);
                }
            }
            // Sans sa racine, le kuzu se dessèche peu a peu.
            KUZU if self.arrive(vrai::KUZU_SECHE) && self.racine_de(p).is_none() => {
                self.world.set(p, AIR, 0);
            }
            _ => {}
        }
    }

    /// Le saguaro monte par son sommet, et lance parfois un bras.
    fn saguaro_pousse(&mut self, p: P3, m: u8) {
        let dessus = add(p, [0, 1, 0]);
        if self.block_at(dessus).0 != AIR {
            return;
        }
        if m < 15 {
            self.world.set(p, SAGUARO, m + 1);
            return;
        }
        let haut = (1..=SAGUARO_HAUT).take_while(|d| self.block_at(add(p, [0, -d, 0])).0 == SAGUARO).count() as i32 + 1;
        // Un bras s'arrete plus tot que le fut.
        let pied = self.block_at(add(p, [0, -haut, 0])).0;
        let borne = if pied == AIR { 3 } else { SAGUARO_HAUT };
        self.world.set(p, SAGUARO, 0);
        if haut >= 3 && pied != AIR && self.rng.range(0, 3) == 0 {
            let d = signal::DIRS4[self.rng.range(0, 4) as usize];
            let q = add(add(p, [0, -1, 0]), d);
            if self.block_at(q).0 == AIR {
                self.world.set(q, SAGUARO, 0);
                return;
            }
        }
        if haut < borne {
            self.world.set(dessus, SAGUARO, 0);
        }
    }

    /// Un saguaro tient au sable, a lui-meme dessous, ou par le cote a un fut qui tient.
    pub(crate) fn saguaro_tient(&self, p: P3) -> bool {
        let porte = |q: P3| self.world.get(add(q, [0, -1, 0])).is_none_or(|(u, _)| items::support_ok(SAGUARO, u));
        porte(p) || signal::DIRS4.iter().any(|d| self.world.get(add(p, *d)).is_none_or(|(u, _)| u == SAGUARO && porte(add(p, *d))))
    }

    /// Un fruit se noue sous le feuillage de son arbre.
    pub(crate) fn fruit_noue(&mut self, p: P3, feuille: B) {
        let Some(f) = woods::leaves_of(feuille).and_then(arbres::fruit) else { return };
        let q = add(p, [0, -1, 0]);
        if self.block_at(q).0 != AIR || !self.arrive(vrai::FRUIT) || !self.bright(q, 9) {
            return;
        }
        let charge = (-1..=1).flat_map(|x| (-1..=1).map(move |z| [x, 0, z])).filter(|d| self.block_at(add(q, *d)).0 == f).count();
        let v = self.vitesse(q, f);
        if charge < 2 && self.rng.chance(v) {
            self.world.set(q, f, 0);
        }
    }

    /// La racine de kuzu dont depend la liane en `p`.
    fn racine_de(&self, p: P3) -> Option<P3> {
        let mut vus: rustc_hash::FxHashSet<P3> = [p].into_iter().collect();
        let mut file = std::collections::VecDeque::from([p]);
        while let Some(q) = file.pop_front() {
            for d in autour() {
                let r = add(q, d);
                match self.world.get(r) {
                    // Un chunk qu'on ne voit pas : dans le doute, elle vit.
                    None => return Some(r),
                    Some((KUZU_RACINE, _)) => return Some(r),
                    Some((KUZU, _)) if (0..3).all(|k| (r[k] - p[k]).abs() <= 2 * plantes::KUZU_AU_LOIN) && vus.insert(r) => file.push_back(r),
                    _ => {}
                }
            }
        }
        None
    }

    /// Le kuzu court : de proche en proche depuis sa racine, une case a la fois (trois la ou il envahit), jamais plus
    /// loin que sa portee, jamais sur un coffre ni devant une porte.
    pub(crate) fn kuzu_court(&mut self, racine: P3) {
        let v = self.vitesse(racine, KUZU_RACINE);
        if v == 0.0 || !self.game.on(shared::gamerules::SPREAD_VINES) {
            return;
        }
        let loin = plantes::portee_du_kuzu(self.dim);
        let dedans = |q: P3| (q[0] - racine[0]).pow(2) + (q[2] - racine[2]).pow(2) <= loin * loin && (q[1] - racine[1]).abs() <= loin;
        let get = |q: P3| self.world.get(q).unwrap_or((BEDROCK, 0));
        let mut vus: rustc_hash::FxHashSet<P3> = [racine].into_iter().collect();
        let mut file = vec![racine];
        let mut libres: Vec<(P3, u8)> = Vec::new();
        while let Some(q) = file.pop() {
            for d in autour() {
                let r = add(q, d);
                if !dedans(r) || !vus.insert(r) {
                    continue;
                }
                match get(r).0 {
                    KUZU => file.push(r),
                    b if b == AIR || b == TALLGRASS || apport::plante_de(b) => {
                        // Par une arete, il faut qu'une des deux cases du coin soit libre : la tige ne traverse pas un mur.
                        let coin = d.iter().filter(|v| **v != 0).count() == 2 && (0..3).filter(|k| d[*k] != 0).all(|k| {
                            let mut e = d;
                            e[k] = 0;
                            opaque(get(add(q, e)).0)
                        });
                        let m = plantes::faces_du_kuzu(&get, r);
                        if m != 0 && !coin {
                            libres.push((r, m));
                        }
                    }
                    _ => {}
                }
            }
        }
        let n = if loin > 8 { 3 } else { 1 };
        for _ in 0..n {
            if libres.is_empty() || !self.rng.chance(v) {
                return;
            }
            let (q, m) = libres.swap_remove(self.rng.range(0, libres.len() as i32) as usize);
            self.world.set(q, KUZU, m);
        }
    }

    /// Le kuzu perd les faces qui ne tiennent plus.
    pub(crate) fn kuzu_reagit(&mut self, p: P3, m: u8) {
        if !signal::DIRS6.iter().all(|d| self.world.get(add(p, *d)).is_some()) {
            return;
        }
        let get = |q: P3| self.world.get(q).unwrap_or((AIR, 0));
        let n = plantes::faces_du_kuzu(&get, p) & m;
        if n != m {
            self.world.set(p, if n == 0 { AIR } else { KUZU }, n);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::terre::{JAPON, USA};
    use shared::usa::contrees as c;

    fn joueur(srv: &mut Server, p: P3) -> u32 {
        let (tx, _rx) = std::sync::mpsc::channel();
        let mut cl = Client::new(tx, [p[0] as f64 + 0.5, p[1] as f64, p[2] as f64 + 2.5]);
        (cl.ready, cl.dim) = (true, srv.dim);
        srv.clients.insert(1, cl);
        1
    }

    fn bloc(srv: &Server, p: P3) -> B {
        srv.world.get(p).unwrap().0
    }

    /// V7 : le kuzu couvre le sol et grimpe au mur, laisse le coffre et la porte libres, s'arrete a sa portee ; sans sa
    /// racine, il seche. Au Japon, il reste sage.
    #[test]
    fn le_kuzu_court_et_s_arrete() {
        let (mut srv, p) = crate::champs::essai::champ(USA, c::PINEDE);
        for dz in -4..=4 {
            for dx in -4..=4 {
                srv.world.set([p[0] + dx, 300, p[2] + dz], STONE, 0);
            }
        }
        for dy in 0..3 {
            srv.world.set([p[0] + 2, 301 + dy, p[2]], STONE, 0);
        }
        let (coffre, porte) = ([p[0] - 2, 301, p[2]], [p[0], 301, p[2] + 3]);
        srv.world.set(coffre, CHEST, 0);
        srv.world.set(porte, DOOR, 0);
        srv.world.set([porte[0], 302, porte[2]], DOOR, DOOR_UPPER);
        srv.world.set(p, KUZU_RACINE, 0);
        for _ in 0..600 {
            srv.kuzu_court(p);
        }
        assert_eq!(bloc(&srv, [p[0] + 1, 303, p[2]]), KUZU, "il grimpe");
        assert_eq!(bloc(&srv, [p[0] + 2, 304, p[2]]), KUZU, "il passe le haut du mur");
        assert_eq!((bloc(&srv, add(coffre, [0, 1, 0])), bloc(&srv, add(porte, [0, 0, -1]))), (AIR, AIR));
        srv.world.set(p, AIR, 0);
        let liane = [p[0] + 1, 303, p[2]];
        for _ in 0..2000 {
            let m = srv.world.get(liane).unwrap();
            srv.tick_plante(liane, m.0, m.1);
        }
        assert_eq!(bloc(&srv, liane), AIR, "sans racine, il seche");
        let (mut srv, p) = crate::champs::essai::champ(JAPON, shared::gen::Pays::Plains);
        srv.world.set(p, KUZU_RACINE, 0);
        for _ in 0..600 {
            srv.kuzu_court(p);
        }
        assert!((-8..=8).flat_map(|x| (-8..=8).map(move |z| (x, z))).filter_map(|(x, z)| srv.world.get([p[0] + x, 301, p[2] + z]).map(|b| (x, z, b.0))).all(|(x, z, b)| b != KUZU || x * x + z * z <= 9));
    }

    /// T7 : le saguaro monte, lance des bras qui tiennent, tombe quand on coupe le fut ; V4 : le verger noue et murit.
    #[test]
    fn le_saguaro_et_le_verger() {
        let (mut srv, p) = crate::champs::essai::champ(USA, c::SONORA);
        srv.temps.hasard = Some(shared::temps::AN);
        srv.world.set(add(p, [0, -2, 0]), STONE, 0);
        srv.world.set(add(p, [0, -1, 0]), SAND, 0);
        srv.world.set(p, SAGUARO, 0);
        for _ in 0..4000 {
            for y in 0..8 {
                for (x, z) in [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)] {
                    let q = add(p, [x, y, z]);
                    if let Some((SAGUARO, m)) = srv.world.get(q) {
                        srv.tick_plante(q, SAGUARO, m);
                    }
                }
            }
        }
        srv.run_updates(5);
        assert!(bloc(&srv, add(p, [0, 4, 0])) == SAGUARO && bloc(&srv, add(p, [0, SAGUARO_HAUT, 0])) != SAGUARO);
        srv.break_block(p, true);
        srv.run_updates(40);
        assert!((1..8).all(|y| bloc(&srv, add(p, [0, y, 0])) != SAGUARO));
        let (mut srv, p) = crate::champs::essai::champ(USA, c::CORNOUILLERS);
        srv.temps.hasard = Some(shared::temps::FRUIT / 20.0);
        let feuille = add(p, [0, 3, 0]);
        srv.world.set(feuille, woods::leaves(woods::POMMIER), 0);
        let fruit = add(p, [0, 2, 0]);
        for _ in 0..2000 {
            srv.fruit_noue(feuille, woods::leaves(woods::POMMIER));
            if let Some((b, m)) = srv.world.get(fruit).filter(|x| x.0 != AIR) {
                srv.tick_plante(fruit, b, m);
            }
        }
        assert_eq!(srv.world.get(fruit), Some((POMMES_BRANCHE, plantes::MUR)));
        assert!(srv.cueille(1, fruit, fruit, POMMES_BRANCHE, plantes::MUR));
        assert!(bloc(&srv, fruit) == AIR && srv.drops.iter().any(|d| d.stack.id == items::APPLE));
    }

    /// Sur la Terre, une pomme se cueille a l'automne ; l'hiver, il n'y a rien a prendre, ni a la main ni en cassant la branche.
    #[test]
    fn les_fruits_ne_sont_murs_qu_a_leur_saison() {
        let (mut srv, _) = crate::champs::essai::champ(USA, c::CORNOUILLERS);
        assert_eq!(srv.fruit_de_saison([0, 300, 0], POMMES_BRANCHE, plantes::MUR), plantes::MUR, "ailleurs, toujours");
        srv.dim = shared::terre::GLOBE;
        let (x, z) = globe::colonne_de(47.37, 8.54);
        let p = [x as i32, 430, z as i32];
        let au = |srv: &mut Server, mois: u32| {
            srv.day = (shared::planete::astres::julien(2027, mois, 20, 12.0) - shared::planete::astres::EPOQUE) as u64;
            (srv.fruit_de_saison(p, POMMES_BRANCHE, plantes::MUR), srv.fruit_de_saison(p, WHEAT, 7))
        };
        assert_eq!(au(&mut srv, 9), (plantes::MUR, 7));
        assert_eq!(au(&mut srv, 1), (0, 7));
    }

    /// Un coquelicot se cueille en juin ; en janvier, il n'y a la qu'une touffe d'herbe, et les abeilles restent chez elles.
    #[test]
    fn les_fleurs_ne_se_cueillent_qu_ouvertes() {
        let (mut srv, _) = crate::champs::essai::champ(USA, c::CORNOUILLERS);
        assert_eq!(srv.cueilli([0, 300, 0], COQUELICOT, 0), Some((COQUELICOT, 0)), "ailleurs, toujours");
        srv.dim = shared::terre::GLOBE;
        let (x, z) = globe::colonne_de(47.37, 8.54);
        let p = [x as i32, 305, z as i32];
        // (Un chunk de la prairie, porte la-bas : il faut voir le ciel.)
        let la = *srv.world.chunks.keys().next().unwrap();
        let chunk = srv.world.chunks.remove(&la).unwrap();
        srv.world.chunks.insert((p[0].div_euclid(16), p[2].div_euclid(16)), chunk);
        let au = |srv: &mut Server, mois: u32| {
            srv.day = (shared::planete::astres::julien(2027, mois, 12, 12.0) - shared::planete::astres::EPOQUE) as u64;
            srv.world.set(p, COQUELICOT, 0);
            (srv.cueilli(p, COQUELICOT, 0), srv.cueilli(p, shared::flowers::NOBANA, 1), srv.cueilli(p, STONE, 0), srv.fleur_ouverte(p), srv.trop_froid_pour_voler(p))
        };
        assert_eq!(au(&mut srv, 6), (Some((COQUELICOT, 0)), Some((shared::flowers::NOBANA, 1)), Some((STONE, 0)), true, false));
        assert_eq!(au(&mut srv, 1), (Some((TALLGRASS, 0)), None, Some((STONE, 0)), false, true));
        // Et l'hiver cache des betes : le papillon, la grenouille, l'hirondelle et l'herisson, pas le rouge-gorge.
        let vues = |srv: &Server| {
            ["papilio_machaon", "rana_temporaria", "hirundo_rustica", "erinaceus_europaeus", "erithacus_rubecula"].map(|n| !srv.se_cache(shared::planete::especes::du_nom(n).unwrap(), p))
        };
        assert_eq!(vues(&srv), [false, false, false, false, true]);
        au(&mut srv, 7);
        assert_eq!(vues(&srv), [true; 5]);
    }

    /// V6 : le manoomin se recolte assis dans une barque, jamais a pied, et ne pousse pas au Japon.
    #[test]
    fn le_manoomin_demande_une_barque() {
        let (mut srv, p) = crate::champs::essai::champ(USA, c::MANOOMIN);
        srv.world.set(p, WATER, 0);
        let riz = add(p, [0, 1, 0]);
        srv.world.set(riz, PLANT_MANOOMIN, plantes::MUR);
        let id = joueur(&mut srv, p);
        assert!(srv.cueille(id, riz, riz, PLANT_MANOOMIN, plantes::MUR));
        assert_eq!(srv.world.get(riz), Some((PLANT_MANOOMIN, plantes::MUR)));
        let at = Vec3::new(p[0] as f64 + 0.5, 302.0, p[2] as f64 + 0.5);
        srv.spawn_mob(shared::mobs::BOAT, at, 0.0, 4.0);
        let barque = srv.mobs.last().unwrap().id;
        srv.clients.get_mut(&id).unwrap().riding = Some(barque);
        assert!(srv.cueille(id, riz, riz, PLANT_MANOOMIN, plantes::MUR));
        assert_eq!(srv.world.get(riz), Some((PLANT_MANOOMIN, 0)));
        assert!(srv.drops.iter().any(|d| d.stack.id == MANOOMIN));
        assert!(srv.terre_refuse(riz, PLANT_MANOOMIN).is_none());
        srv.world.set(riz, AIR, 0);
        srv.clients.get_mut(&id).unwrap().inv[0] = Some(Stack::new(MANOOMIN, 2));
        srv.clients.get_mut(&id).unwrap().sel = 0;
        assert!(srv.cueille(id, p, p, WATER, 0));
        assert_eq!(bloc(&srv, riz), PLANT_MANOOMIN);
        let (srv, p) = crate::champs::essai::champ(JAPON, shared::gen::Pays::Swamp);
        assert!(srv.terre_refuse(p, PLANT_MANOOMIN).is_some());
    }

    /// V6 : la seve coule au froid d'un arbre vivant, une fois par demi-journee.
    #[test]
    fn la_seve_coule_au_froid() {
        for (contree, coule) in [(c::NOUVELLE_ANGLETERRE, true), (c::BAYOU, false)] {
            let (mut srv, p) = crate::champs::essai::champ(USA, contree);
            srv.world.set(p, woods::log(woods::ERABLE), 0);
            srv.world.set(add(p, [0, 1, 0]), woods::leaves(woods::ERABLE), woods::LEAF_WILD);
            let id = joueur(&mut srv, p);
            let cl = srv.clients.get_mut(&id).unwrap();
            cl.mode = shared::rules::SURVIVAL;
            cl.sel = 0;
            cl.inv[0] = Some(Stack::new(items::BUCKET, 2));
            for _ in 0..2 {
                assert!(srv.cueille(id, p, p, woods::log(woods::ERABLE), 0));
            }
            let n = srv.clients[&id].inv.iter().flatten().filter(|s| s.id == SEAU_SEVE).count();
            assert_eq!(n, coule as usize);
        }
    }
}
