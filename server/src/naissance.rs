//! Naissance et disparition des creatures, comme NaturalSpawner et Mob.checkDespawn de Minecraft 26.3, dans le
//! monde d'en haut :
//! - les chunks a portee (17 x 17 autour de chaque joueur) ; plafonds par categorie proportionnes a leur nombre :
//!   70 monstres et 10 animaux pour 289 chunks ;
//! - a chaque tick pour les monstres, tous les 400 ticks pour les animaux : dans chaque chunk, un point au hasard
//!   (une hauteur entre le fond et le dessus de la colonne), trois groupes au plus, chacun d'un genre tire selon
//!   son poids (tsuchigumo, oni, samourai squelette, lanterne hantee 100 ; yurei 10 ; dans les plaines et les
//!   neiges, l'oni 95 et le kusare-uma 5, seul, un oni en selle qui tient un hoko de fer ; tanuki 12, sanglier et
//!   grue 10, cerf 8 ; l'okami 5 dans les forets de cerisiers et d'erables, 8 dans les cedres et les neiges, par
//!   meutes de quatre), en marchant au hasard de 0 a 5 blocs par pas ; jamais a moins de 24 blocs d'un joueur,
//!   quatre au plus par chunk ;
//! - un monstre nait dans le noir : le ciel ne doit pas depasser un tirage de 0 a 31, aucune lumiere de bloc,
//!   et la lumiere de l'instant ne pas depasser un tirage de 0 a 7 ; sur un bloc plein (pas la roche-mere) ;
//! - un animal nait sur l'herbe (l'okami aussi sur la neige), a plus de 8 de lumiere ;
//! - dans les villages, des neko errants (voir `compagnons`) ;
//! - un chunk neuf a une chance sur dix de naitre avec un troupeau ;
//! - un monstre a plus de 128 blocs de tout joueur disparait ; au-dela de 32, une fois reste 600 ticks sans
//!   joueur proche, une chance sur 800 par tick ; les animaux restent. En paisible, les monstres s'en vont.
use super::*;
use shared::blocks::*;
use shared::mobs as mk;

/// Un genre dans la liste d'un biome : poids, taille de groupe.
#[derive(Clone, Copy)]
struct Entry {
    kind: u8,
    weight: u32,
    min: u32,
    max: u32,
}

const MONSTERS: &[Entry] = &[
    Entry { kind: mk::SPIDER, weight: 100, min: 4, max: 4 },
    Entry { kind: mk::ZOMBIE, weight: 100, min: 4, max: 4 },
    Entry { kind: mk::SKELETON, weight: 100, min: 4, max: 4 },
    Entry { kind: mk::BOMBYX, weight: 100, min: 4, max: 4 },
    Entry { kind: mk::SHADE, weight: 10, min: 1, max: 4 },
];

const CREATURES: &[Entry] = &[
    Entry { kind: mk::SHEEP, weight: 12, min: 4, max: 4 },
    Entry { kind: mk::PIG, weight: 10, min: 4, max: 4 },
    Entry { kind: mk::CHICKEN, weight: 10, min: 4, max: 4 },
    Entry { kind: mk::COW, weight: 8, min: 4, max: 4 },
];

/// Les animaux d'un biome : ceux de partout, et l'okami dans les forets (5, par quatre), les cedres et les neiges
/// (8, par quatre), comme le loup des forets, de la taiga et de la taiga enneigee ; dans les plaines, l'uma (5, par
/// 2 a 6) et la roba (1, par 1 a 3), comme le cheval et l'ane ; dans les Alpes, la kamoshika (5, par 4 a 6), comme
/// le lama des collines venteuses ; dans les dunes, le rakuda (1, seul), comme le chameau du desert.
fn creatures(biome: shared::gen::Biome) -> Vec<Entry> {
    use shared::gen::Biome;
    let mut list = CREATURES.to_vec();
    match biome {
        Biome::Plains => {
            list.push(Entry { kind: mk::UMA, weight: 5, min: 2, max: 6 });
            list.push(Entry { kind: mk::ROBA, weight: 1, min: 1, max: 3 });
        }
        Biome::Mountain => list.push(Entry { kind: mk::KAMOSHIKA, weight: 5, min: 4, max: 6 }),
        Biome::Desert => list.push(Entry { kind: mk::RAKUDA, weight: 1, min: 1, max: 1 }),
        _ => {}
    }
    let wolves = match biome {
        Biome::Cedar | Biome::Snow => 8,
        Biome::Forest | Biome::Maple => 5,
        _ => 0,
    };
    if wolves > 0 {
        list.push(Entry { kind: mk::OKAMI, weight: wolves, min: 4, max: 4 });
    }
    list
}

/// Les animaux du biome au centre de ce chunk.
fn creatures_of(seed: u32, key: (i32, i32)) -> Vec<Entry> {
    creatures(shared::gen::column(seed, key.0 * 16 + 8, key.1 * 16 + 8).1)
}

/// Le sol ou nait un animal : l'herbe ; pour l'okami, aussi la neige ; pour la kamoshika, aussi la roche et la
/// neige des Alpes (qui n'ont pas d'herbe) ; pour le rakuda, le sable seul.
fn animal_ground(kind: u8, b: B) -> bool {
    match kind {
        mk::RAKUDA => b == SAND,
        mk::KAMOSHIKA => matches!(b, GRASS | STONE | SNOW),
        mk::OKAMI => matches!(b, GRASS | SNOW),
        _ => b == GRASS,
    }
}

/// Plafonds pour 289 chunks (17 x 17), et chunks par joueur.
const MONSTER_CAP: usize = 70;
const CREATURE_CAP: usize = 10;
const MAGIC: usize = 289;
/// Pas plus de quatre naissances par chunk et par passage.
const CLUSTER: usize = 4;
/// Les monstres d'un biome : ceux de partout, et dans les plaines et les neiges le kusare-uma (5, seul) qui prend sa
/// part a l'oni (95), comme le cheval zombie des plaines (commonSpawnWithZombieHorse, snowySpawns).
fn monsters(biome: shared::gen::Biome) -> Vec<Entry> {
    use shared::gen::Biome;
    let mut list = MONSTERS.to_vec();
    if matches!(biome, Biome::Plains | Biome::Snow) {
        for e in list.iter_mut().filter(|e| e.kind == mk::ZOMBIE) {
            e.weight = 95;
        }
        list.push(Entry { kind: mk::KUSARE_UMA, weight: 5, min: 1, max: 1 });
    }
    list
}

fn monsters_of(seed: u32, key: (i32, i32)) -> Vec<Entry> {
    monsters(shared::gen::column(seed, key.0 * 16 + 8, key.1 * 16 + 8).1)
}

/// Mesures de lumiere par tick au plus (le reste attend le tick suivant).
const LIGHT_BUDGET: usize = 24;

/// Les animaux ne disparaissent pas ; les monstres, si (sauf le Ryujin).
pub(crate) fn despawns(kind: u8) -> bool {
    mk::hostile(kind) && kind != mk::WYRM
}

/// Categorie de naissance : monstre (le kusare-uma en est un), animal, ou aucune (villageois, chariots, abeilles des
/// ruches...).
fn is_monster(kind: u8) -> bool {
    (mk::hostile(kind) && kind != mk::WYRM) || kind == mk::KUSARE_UMA
}

fn is_creature(kind: u8) -> bool {
    matches!(kind, mk::COW | mk::PIG | mk::SHEEP | mk::CHICKEN | mk::BEE | mk::OKAMI | mk::NEKO | mk::UMA | mk::ROBA | mk::RABA | mk::KAMOSHIKA | mk::RAKUDA | mk::HONE_UMA)
}

impl Server {
    /// Un tick de naissances naturelles (monde d'en haut).
    pub(crate) fn natural_spawn(&mut self) {
        if !self.spawning || self.dim != 0 || !self.game.on(shared::gamerules::SPAWN_MOBS) {
            return;
        }
        // Les chunks neufs : un troupeau une fois sur dix.
        for key in std::mem::take(&mut self.world.new_chunks) {
            if self.rng.d() < 0.1 {
                self.herd_for_chunk(key);
            }
        }
        self.cat_spawner();
        let players: Vec<Vec3> = self.clients.values().filter(|c| c.ready && !c.dead && c.dim == self.dim && c.mode != shared::rules::SPECTATOR).map(|c| Vec3::from(c.pos)).collect();
        if players.is_empty() {
            return;
        }
        let mut chunks: Vec<(i32, i32)> = Vec::new();
        let mut seen = HashSet::new();
        for p in &players {
            let (cx, cz) = (p.x.floor() as i32 >> 4, p.z.floor() as i32 >> 4);
            for dz in -8..=8 {
                for dx in -8..=8 {
                    let k = (cx + dx, cz + dz);
                    if self.world.chunks.contains_key(&k) && seen.insert(k) {
                        chunks.push(k);
                    }
                }
            }
        }
        let n = chunks.len();
        let monster_cap = MONSTER_CAP * n / MAGIC;
        let creature_cap = CREATURE_CAP * n / MAGIC;
        let mut monsters = self.mobs.iter().filter(|m| is_monster(m.kind)).count();
        let mut creatures = self.mobs.iter().filter(|m| is_creature(m.kind)).count();
        let hostile_on = self.game.on(shared::gamerules::SPAWN_MONSTERS) && self.rules.difficulty != shared::rules::PEACEFUL;
        let friendly = self.tick % 400 == 0;
        // Les chunks dans un ordre tire au hasard.
        for i in (1..chunks.len()).rev() {
            let j = self.rng.range(0, i as i32 + 1) as usize;
            chunks.swap(i, j);
        }
        let mut budget = LIGHT_BUDGET;
        for key in chunks {
            if hostile_on && monsters < monster_cap {
                let list = monsters_of(self.world.seed, key);
                monsters += self.spawn_in_chunk(key, &list, true, &players, &mut budget);
            }
            if friendly && creatures < creature_cap {
                let list = creatures_of(self.world.seed, key);
                creatures += self.spawn_in_chunk(key, &list, false, &players, &mut budget);
            }
        }
    }

    /// Un genre tire au sort selon les poids.
    fn pick(&mut self, list: &[Entry]) -> usize {
        let total: u32 = list.iter().map(|e| e.weight).sum();
        let mut roll = self.rng.range(0, total as i32) as u32;
        for (i, e) in list.iter().enumerate() {
            if roll < e.weight {
                return i;
            }
            roll -= e.weight;
        }
        0
    }

    /// Les essais de naissance d'un chunk pour une categorie. Renvoie le nombre de nes.
    fn spawn_in_chunk(&mut self, key: (i32, i32), list: &[Entry], monster: bool, players: &[Vec3], budget: &mut usize) -> usize {
        let x = key.0 * 16 + self.rng.range(0, 16);
        let z = key.1 * 16 + self.rng.range(0, 16);
        let Some(top) = (1..H as i32).rev().find(|&y| self.world.get([x, y, z]).is_some_and(|(b, _)| b != AIR)) else { return 0 };
        let y = self.rng.range(1, top + 2);
        if self.world.get([x, y, z]).is_none_or(|(b, _)| opaque(b)) {
            return 0;
        }
        let mut born = 0;
        for _ in 0..3 {
            let (mut px, mut pz) = (x, z);
            let mut entry: Option<usize> = None;
            // Une harde d'uma ou de kamoshika partage sa robe.
            let mut robe = None;
            let mut size = (self.rng.d() * 4.0).ceil().max(1.0) as u32;
            let mut tries = 0;
            while tries < size {
                tries += 1;
                px += self.rng.range(0, 6) - self.rng.range(0, 6);
                pz += self.rng.range(0, 6) - self.rng.range(0, 6);
                let pos = Vec3::new(px as f64 + 0.5, y as f64, pz as f64 + 0.5);
                let near = players.iter().map(|p| p.distance(pos)).fold(f64::MAX, f64::min);
                if near <= 24.0 || (monster && near > 128.0) {
                    continue;
                }
                // Le genre se tire au premier point assez loin ; la taille du groupe vient avec lui.
                let e = match entry {
                    Some(e) => e,
                    None => {
                        let e = self.pick(list);
                        size = list[e].min + self.rng.range(0, (list[e].max - list[e].min + 1) as i32) as u32;
                        entry = Some(e);
                        e
                    }
                };
                let kind = list[e].kind;
                if !self.fits(kind, pos) {
                    continue;
                }
                let floor = [px, y - 1, pz];
                let Some((fb, fm)) = self.world.get(floor) else { continue };
                if self.world.get([px, y, pz]).is_some_and(|(b, _)| matches!(b, WATER | LAVA)) {
                    continue;
                }
                let ok = if monster {
                    let ground = blocks::solid(fb, fm) && shape(fb) == Shape::Cube && !matches!(fb, BEDROCK | LEAVES | CEDAR_LEAVES | MAPLE_LEAVES | WISTERIA) && !shared::dyes::is_glass(fb);
                    if !ground || *budget == 0 {
                        false
                    } else {
                        *budget -= 1;
                        self.dark_enough([px, y, pz])
                    }
                } else if !animal_ground(kind, fb) {
                    false
                } else if *budget == 0 {
                    false
                } else {
                    *budget -= 1;
                    self.bright([px, y, pz], 9)
                };
                if !ok {
                    continue;
                }
                let id = self.next_drop;
                self.spawn_mob(kind, pos, 0.0, mk::max_hp(kind));
                self.herd_robe(id, &mut robe);
                if kind == mk::KUSARE_UMA {
                    self.zombie_jockey(id);
                }
                born += 1;
                if born >= CLUSTER {
                    return born;
                }
            }
        }
        born
    }

    /// Monster.isDarkEnoughToSpawn : le ciel au plus un tirage de 0 a 31, aucune lumiere de bloc, et la lumiere de
    /// l'instant (le ciel assombri, 10 crans sous l'orage) au plus un tirage de 0 a 7.
    pub(crate) fn dark_enough(&mut self, p: [i32; 3]) -> bool {
        let roll_sky = self.rng.range(0, 32) as u8;
        let roll = self.rng.range(0, 8) as u8;
        let (sky, block) = self.light_levels(p, true, 0);
        if sky > roll_sky || block > 0 {
            return false;
        }
        let darken = if self.weather.rain && self.weather.thunder { 10 } else { self.sky_darken() };
        sky.saturating_sub(darken).max(block) <= roll
    }

    /// Un troupeau a la naissance d'un chunk : un genre tire au sort, quatre betes sur l'herbe a ciel ouvert.
    fn herd_for_chunk(&mut self, key: (i32, i32)) {
        let list = creatures_of(self.world.seed, key);
        let e = self.pick(&list);
        let kind = list[e].kind;
        let (x0, z0) = (key.0 * 16 + self.rng.range(0, 16), key.1 * 16 + self.rng.range(0, 16));
        let mut robe = None;
        let (lo, hi) = (list[e].min, list[e].max);
        let n = if lo == hi { hi } else { lo + self.rng.range(0, (hi - lo + 1) as i32) as u32 };
        for _ in 0..n {
            let x = (x0 + self.rng.range(0, 5) - self.rng.range(0, 5)).clamp(key.0 * 16, key.0 * 16 + 15);
            let z = (z0 + self.rng.range(0, 5) - self.rng.range(0, 5)).clamp(key.1 * 16, key.1 * 16 + 15);
            let Some(top) = self.top_solid(x, z) else { continue };
            if self.world.get([x, top, z]).is_none_or(|(b, _)| !animal_ground(kind, b)) {
                continue;
            }
            let pos = Vec3::new(x as f64 + 0.5, top as f64 + 1.0, z as f64 + 0.5);
            if self.fits(kind, pos) {
                let id = self.next_drop;
                self.spawn_mob(kind, pos, 0.0, mk::max_hp(kind));
                self.herd_robe(id, &mut robe);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;

    fn join(srv: &mut Server, at: [f64; 3]) -> mpsc::Receiver<ServerMsg> {
        let (tx, rx) = mpsc::channel();
        let mut c = Client::new(tx, at);
        c.ready = true;
        srv.clients.insert(1, c);
        rx
    }

    /// Une grande salle de pierre close, dans le noir, en altitude.
    fn cave(srv: &mut Server) -> [i32; 3] {
        for dz in -3..=3 {
            for dx in -3..=3 {
                srv.world.ensure((dx, dz));
            }
        }
        for y in 290..=296 {
            for z in -40i32..=40 {
                for x in -40i32..=40 {
                    let wall = y == 290 || y == 296 || x == -40 || x == 40 || z == -40 || z == 40;
                    srv.world.set([x, y, z], if wall { STONE } else { AIR }, 0);
                }
            }
        }
        srv.world.updates.clear();
        [0, 291, 0]
    }

    #[test]
    fn darkness_rule_of_minecraft() {
        let mut srv = Server::new(7, None);
        let c = cave(&mut srv);
        let p = [c[0] + 10, c[1], c[2]];
        assert!((0..50).all(|_| srv.dark_enough(p)), "dans le noir complet, toujours");
        srv.world.set([p[0] + 3, p[1], p[2]], TORCH, 0);
        assert!((0..50).all(|_| !srv.dark_enough(p)), "une lanterne a trois blocs : jamais");
        // A ciel ouvert : jamais a midi, parfois a minuit (le ciel sous un tirage de 32, puis 4 sous un tirage de 8).
        let sky = [p[0], 300, p[2]];
        srv.time = 0.25;
        assert!((0..200).all(|_| !srv.dark_enough(sky)));
        srv.time = 0.75;
        let yes = (0..2000).filter(|_| srv.dark_enough(sky)).count();
        assert!((300..700).contains(&yes), "environ un quart des tirages : {yes}");
    }

    #[test]
    fn monsters_spawn_in_the_dark_far_from_players_and_despawn() {
        let mut srv = Server::new(7, None);
        let c = cave(&mut srv);
        let _rx = join(&mut srv, [c[0] as f64 + 0.5, c[1] as f64, c[2] as f64 + 0.5]);
        srv.rules.difficulty = shared::rules::NORMAL;
        srv.mobs.clear();
        for t in 0..400 {
            srv.tick = t;
            srv.natural_spawn();
        }
        let monsters: Vec<Vec3> = srv.mobs.iter().filter(|m| mk::hostile(m.kind)).map(|m| m.pos).collect();
        assert!(!monsters.is_empty(), "des monstres naissent dans le noir");
        let me = Vec3::new(c[0] as f64 + 0.5, c[1] as f64, c[2] as f64 + 0.5);
        assert!(monsters.iter().all(|p| p.distance(me) > 24.0), "jamais a moins de 24 blocs");
        // 49 chunks a portee : 70 x 49 / 289 = 11 monstres ; comme dans Minecraft, le dernier passage peut finir
        // son groupe (quatre au plus par chunk).
        assert!(monsters.len() < 70 * 49 / 289 + CLUSTER, "{} monstres", monsters.len());
        // Le joueur s'en va a 200 blocs : ils disparaissent.
        srv.clients.get_mut(&1).unwrap().pos = [200.5, 291.0, 0.5];
        srv.tick_mobs();
        assert!(srv.mobs.iter().all(|m| !mk::hostile(m.kind)), "a plus de 128 blocs, tout de suite");
        // En paisible, ceux qui restent s'en vont aussi.
        srv.clients.get_mut(&1).unwrap().pos = [0.5, 291.0, 0.5];
        srv.spawn_mob(mk::ZOMBIE, Vec3::new(30.5, 291.0, 0.5), 0.0, 20.0);
        srv.rules.difficulty = shared::rules::PEACEFUL;
        srv.tick_mobs();
        assert!(srv.mobs.iter().all(|m| !mk::hostile(m.kind)));
    }

    #[test]
    fn new_chunks_may_bring_a_herd() {
        let mut srv = Server::new(7, None);
        srv.world.ensure((0, 0));
        for dz in 0..16 {
            for dx in 0..16 {
                srv.world.set([dx, 300, dz], GRASS, 0);
                for dy in 1..=6 {
                    srv.world.set([dx, 300 + dy, dz], AIR, 0);
                }
            }
        }
        for _ in 0..20 {
            srv.herd_for_chunk((0, 0));
        }
        assert!(srv.mobs.iter().any(|m| matches!(m.kind, mk::COW | mk::PIG | mk::SHEEP | mk::CHICKEN)));
        assert!(srv.mobs.iter().all(|m| m.age >= 0.0));
    }

    /// Plaines et neiges : un kusare-uma (poids 5) parmi les oni (95) ; ailleurs, les oni seuls (poids 100).
    #[test]
    fn plains_breed_kusare_uma() {
        use shared::gen::Biome;
        let plains = monsters(Biome::Plains);
        let weight = |l: &[Entry], k: u8| l.iter().filter(|e| e.kind == k).map(|e| e.weight).sum::<u32>();
        assert_eq!((weight(&plains, mk::ZOMBIE), weight(&plains, mk::KUSARE_UMA)), (95, 5));
        assert_eq!(weight(&monsters(Biome::Snow), mk::KUSARE_UMA), 5);
        let forest = monsters(Biome::Forest);
        assert_eq!((weight(&forest, mk::ZOMBIE), weight(&forest, mk::KUSARE_UMA)), (100, 0));
        assert!(is_monster(mk::KUSARE_UMA) && is_creature(mk::HONE_UMA));
    }
}
