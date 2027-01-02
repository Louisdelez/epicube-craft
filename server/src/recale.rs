//! Les essais du recalage G8 : ce que la toile, la roche ardente et les colonnes de bulles font aux creatures et aux
//! objets, et la voix des tetes sur le taiko, comme dans Minecraft 26.3.
use crate::{Client, Server, Stack};
use glam::DVec3 as Vec3;
use shared::blocks::{AIR, COBWEB, NOTE, STONE, WATER};
use shared::mobs as mk;
use shared::proto::ServerMsg;

/// Un monde de pierre a y 199, de l'air au-dessus.
fn flat() -> Server {
    let mut srv = Server::new(7, None);
    srv.spawning = false;
    srv.world.ensure((0, 0));
    for x in 0..16 {
        for z in 0..16 {
            srv.world.set([x, 199, z], STONE, 0);
            for y in 200..212 {
                srv.world.set([x, y, z], AIR, 0);
            }
        }
    }
    srv
}

fn ticks(srv: &mut Server, n: usize) {
    for _ in 0..n {
        srv.world.rt += 1;
        srv.tick_mobs();
        srv.tick_drops();
    }
}

/// La toile retient la vache qui y tombe ; la tsuchigumo y passe.
#[test]
fn the_web_holds_what_falls_in() {
    let mut srv = flat();
    for y in 200..210 {
        srv.world.set([4, y, 4], COBWEB, 0);
        srv.world.set([10, y, 10], COBWEB, 0);
    }
    srv.spawn_mob(mk::COW, Vec3::new(4.5, 208.0, 4.5), 1.0, 10.0);
    srv.spawn_mob(mk::SPIDER, Vec3::new(10.5, 208.0, 10.5), 1.0, 16.0);
    ticks(&mut srv, 20);
    let y = |k: shared::mobs::Espece, srv: &Server| srv.mobs.iter().find(|m| m.kind == k).unwrap().pos.y;
    assert!(y(mk::COW, &srv) > 207.7, "la vache reste prise : {}", y(mk::COW, &srv));
    assert!(y(mk::SPIDER, &srv) < 205.0, "la tsuchigumo tombe : {}", y(mk::SPIDER, &srv));
}

/// La roche ardente brule la vache qui y marche, pas le wanyudo.
#[test]
fn the_ardent_rock_burns_the_walkers() {
    let mut srv = flat();
    for x in 2..8 {
        for z in 2..8 {
            srv.world.set([x, 199, z], shared::awa::ARDENT, 0);
        }
    }
    srv.spawn_mob(mk::COW, Vec3::new(4.5, 200.0, 4.5), 1.0, 10.0);
    srv.spawn_mob(mk::COW, Vec3::new(12.5, 200.0, 12.5), 1.0, 10.0);
    ticks(&mut srv, 40);
    let hp: Vec<f64> = srv.mobs.iter().map(|m| m.hp).collect();
    assert!(hp[0] < 7.0 && hp[1] == 10.0, "{hp:?}");
}

/// Une colonne montante remonte la vache et l'objet ; une colonne descendante les tire au fond.
#[test]
fn the_bubbles_carry_creatures_and_items() {
    let mut srv = flat();
    for (x, foot, meta) in [(4, shared::blocks::SOUL_SAND, shared::awa::UP), (10, shared::awa::ARDENT, shared::awa::DOWN)] {
        srv.world.set([x, 199, 4], foot, 0);
        for y in 200..206 {
            srv.world.set([x, y, 4], WATER, meta);
            for (dx, dz) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                srv.world.set([x + dx, y, 4 + dz], STONE, 0);
            }
        }
    }
    srv.spawn_mob(mk::COW, Vec3::new(4.5, 200.2, 4.5), 1.0, 10.0);
    srv.spawn_drop(Vec3::new(10.5, 204.5, 4.5), Vec3::ZERO, Stack::new(shared::items::STICK, 1), 0.0);
    ticks(&mut srv, 20);
    let cow = srv.mobs.iter().find(|m| m.kind == mk::COW).unwrap().pos.y;
    assert!(cow > 203.0, "la vache monte : {cow}");
    let stick = srv.drops.iter().find(|d| d.stack.id == shared::items::STICK).unwrap().pos.y;
    // (Un baton flotte : l'eau qui plonge l'emmene quand meme, de deux metres en une seconde.)
    assert!(stick < 203.0, "l'objet descend : {stick}");
}

/// Une tete posee sur le taiko lui prete la voix de sa creature ; un autre bloc le rend muet.
#[test]
fn a_head_gives_the_drum_its_voice() {
    let mut srv = flat();
    let (tx, rx) = std::sync::mpsc::channel();
    let mut cl = Client::new(tx, [4.5, 200.0, 2.5]);
    cl.ready = true;
    srv.clients.insert(1, cl);
    srv.world.set([4, 200, 4], NOTE, 0);
    srv.world.set([4, 201, 4], shared::dokuro::HONE, 0);
    srv.drum([4, 200, 4], 3);
    let heard: Vec<(u8, u8)> = rx.try_iter().filter_map(|m| match m {
        ServerMsg::Sound { kind, pitch, .. } => Some((kind, pitch)),
        _ => None,
    }).collect();
    assert!(heard.contains(&(shared::proto::sound::HEAD_VOICE, mk::SKELETON as u8)), "{heard:?}");
    srv.world.set([4, 201, 4], STONE, 0);
    srv.drum([4, 200, 4], 3);
    assert!(!rx.try_iter().any(|m| matches!(m, ServerMsg::Sound { .. })));
}
