//! Les essais de G9 : inimitiés et cibles, robes de climat et œufs, boss, raids et finitions de comportement,
//! comme dans Minecraft 26.3.
use super::*;
use shared::blocks::{STONE, WATER};

/// Un monde de pierre à y 199, de l'air au-dessus, la nuit.
fn flat() -> Server {
    let mut srv = Server::new(7, None);
    srv.spawning = false;
    srv.time = 0.75;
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

fn spawn(srv: &mut Server, kind: shared::mobs::Espece, at: Vec3) -> u32 {
    let id = srv.next_drop;
    srv.spawn_mob(kind, at, 0.0, mk::max_hp(kind));
    id
}

fn mob(srv: &Server, id: u32) -> &Mob {
    srv.mobs.iter().find(|m| m.id == id).expect("la creature")
}

/// Le samouraï squelette sans joueur en vue vise le Niō et lui tire dessus (AbstractSkeleton : IronGolem).
#[test]
fn the_skeleton_shoots_the_nio() {
    let mut srv = flat();
    let s = spawn(&mut srv, mk::SKELETON, Vec3::new(3.5, 200.0, 8.5));
    let n = spawn(&mut srv, mk::NIO, Vec3::new(12.5, 200.0, 8.5));
    let mut hunted = false;
    let mut shot = false;
    for _ in 0..200 {
        ticks(&mut srv, 1);
        hunted |= srv.mobs.iter().any(|m| m.id == s && m.hunt == Some(n));
        shot |= srv.projs.iter().any(|p| p.by == Some(s));
    }
    assert!(hunted && shot, "vise {hunted}, tire {shot}");
}

/// L'oni chasse le petit umigame sur la plage, pas dans l'eau ; le gashadokuro, l'inoshishi-bito.
#[test]
fn the_monsters_hunt_their_quarry() {
    let body = |kind, baby, land| compagnons::Body { id: 1, kind, pos: Vec3::ZERO, hw: 0.5, h: 1.0, on_bed: None, tame: false, baby, land };
    assert!(tsukimono::quarry(mk::ZOMBIE, &body(mk::UMIGAME, true, true)));
    assert!(!tsukimono::quarry(mk::ZOMBIE, &body(mk::UMIGAME, true, false)), "pas dans l'eau");
    assert!(!tsukimono::quarry(mk::ZOMBIE, &body(mk::UMIGAME, false, true)), "pas l'adulte");
    assert!(tsukimono::quarry(mk::SKELETON, &body(mk::NIO, false, true)) && tsukimono::quarry(mk::SPIDER, &body(mk::NIO, false, true)));
    assert!(tsukimono::quarry(mk::GASHADOKURO, &body(mk::INOSHISHI_BITO, false, true)));
    assert!(tsukimono::quarry(mk::FUNAYUREI, &body(mk::OSANSHOUO, false, false)) && !tsukimono::quarry(mk::ZOMBIE, &body(mk::OSANSHOUO, false, false)));
    assert!(osanshouo::always(mk::FUNAYUREI) && osanshouo::hunted(mk::O_SHACHIHOKO));
    let mut srv = flat();
    let o = spawn(&mut srv, mk::ZOMBIE, Vec3::new(3.5, 200.0, 8.5));
    let t = srv.next_drop;
    srv.spawn_mob(mk::UMIGAME, Vec3::new(9.5, 200.0, 8.5), -mk::BABY_TIME, mk::max_hp(mk::UMIGAME));
    let mut hunted = false;
    for _ in 0..100 {
        ticks(&mut srv, 1);
        hunted |= srv.mobs.iter().any(|m| m.id == o && m.hunt == Some(t));
    }
    assert!(hunted, "l'oni court sur le petit umigame");
}

/// Le gaki blessé par une créature s'en prend à elle, et ses frères avec lui.
#[test]
fn the_gaki_turns_on_the_creature_that_hurts_him() {
    let mut srv = flat();
    let g = spawn(&mut srv, mk::GAKI, Vec3::new(4.5, 200.0, 4.5));
    let h = spawn(&mut srv, mk::GAKI, Vec3::new(6.5, 200.0, 4.5));
    let s = spawn(&mut srv, mk::SKELETON, Vec3::new(12.5, 200.0, 12.5));
    srv.gaki_mob_struck(g, s);
    for id in [g, h] {
        assert!(mob(&srv, id).hunt == Some(s) && mob(&srv, id).gaki.anger > 0);
    }
}

/// Le Ryūjin ne prend que le quart (plus un) des coups hors de la tête.
#[test]
fn the_ryujin_takes_a_quarter_outside_the_head() {
    let mut srv = flat();
    let w = spawn(&mut srv, mk::WYRM, Vec3::new(8.5, 205.0, 8.5));
    let m = srv.mobs.iter_mut().find(|m| m.id == w).unwrap();
    m.yaw = 0.0;
    let at = m.pos;
    ryujin::aim_head(m, at + Vec3::new(10.0, 1.0, 0.0), Vec3::new(-1.0, 0.0, 0.0));
    assert!((taken(m, 20.0) - 6.0).abs() < 1e-9, "le corps : 20 / 4 + 1");
    ryujin::aim_head(m, at + Vec3::new(0.0, 1.0, 10.0), Vec3::new(0.0, 0.0, -1.0));
    assert!((taken(m, 20.0) - 20.0).abs() < 1e-9, "la tete : tout");
    assert!((taken(m, 0.5) - 0.625).abs() < 1e-9, "un petit coup au corps : 0,5 / 4 + 0,5");
}

/// La sazae-oni sans sol s'accroche au mur voisin, et le montre.
#[test]
fn the_sazae_oni_clings_to_the_wall() {
    let mut srv = flat();
    srv.world.set([6, 205, 5], STONE, 0);
    let z = spawn(&mut srv, mk::SAZAE_ONI, Vec3::new(5.5, 205.0, 5.5));
    ticks(&mut srv, 3);
    let m = mob(&srv, z);
    assert_eq!((cell(m.pos), m.sazae.face), ([5, 205, 5], 5), "accrochee a l'est");
    let s = sazae::shown_state(m).unwrap();
    assert_eq!(((s >> 7) & 1) | (((s >> 13) & 3) << 1), 5);
}

/// La grue pond l'œuf de son climat ; l'œuf lancé fait éclore une grue de ce climat ; le petit prend la robe d'un
/// parent.
#[test]
fn the_cranes_lay_the_eggs_of_their_climate() {
    let mut srv = flat();
    let c = spawn(&mut srv, mk::CHICKEN, Vec3::new(4.5, 200.0, 4.5));
    if let Some(m) = srv.mobs.iter_mut().find(|m| m.id == c) {
        (m.pet.variant, m.egg) = (climat::WARM, 0.0);
    }
    assert_eq!(climat::shown_state(mob(&srv, c)), Some(climat::WARM as i16));
    ticks(&mut srv, 2);
    assert!(srv.drops.iter().any(|d| d.stack.id == items::CHA_TAMAGO), "l'oeuf brun");
    // Elle garde sa robe d'une partie a l'autre.
    let garde = srv.mob_saves().into_iter().find(|s| s.kind == mk::CHICKEN).unwrap();
    let mut autre = flat();
    autre.restore_mob(garde);
    assert_eq!(autre.mobs[0].pet.variant, climat::WARM);
    let chick = srv.next_drop;
    srv.hatch(Vec3::new(8.5, 200.0, 8.5), items::AO_TAMAGO);
    assert!(mob(&srv, chick).age < 0.0 && mob(&srv, chick).pet.variant == climat::COLD);
    assert!(shared::craft::fits(shared::craft::ANY_EGG, items::AO_TAMAGO) && shared::craft::smelt(items::CHA_TAMAGO) == Some(items::TAMAGOYAKI));
}

/// Pendant un raid, la yamauba lance sa fiole de régénération à l'assaillant blessé.
#[test]
fn the_yamauba_heals_the_raiders() {
    let mut srv = flat();
    let y = spawn(&mut srv, mk::YAMAUBA, Vec3::new(4.5, 200.0, 4.5));
    let s = spawn(&mut srv, mk::SANZOKU, Vec3::new(9.5, 200.0, 4.5));
    for m in srv.mobs.iter_mut() {
        m.raid = Some(77);
        if m.id == s {
            m.hp = 10.0;
        }
    }
    let mut healed = false;
    for _ in 0..10 {
        ticks(&mut srv, 1);
        healed |= srv.projs.iter().any(|p| p.by == Some(y) && p.stack.and_then(|st| shared::potion::of(&st)) == Some(shared::potion::REGENERATION));
    }
    assert!(healed);
}

/// Le fugu gonflé pique la vache qui le touche, et l'empoisonne.
#[test]
fn the_fugu_stings_creatures_too() {
    let mut srv = flat();
    for x in 2..10 {
        for z in 2..10 {
            for y in 200..203 {
                srv.world.set([x, y, z], WATER, 0);
            }
        }
    }
    let f = spawn(&mut srv, mk::FUGU, Vec3::new(5.5, 200.5, 5.5));
    let c = spawn(&mut srv, mk::COW, Vec3::new(6.0, 200.5, 5.5));
    let mut stung = false;
    for _ in 0..80 {
        ticks(&mut srv, 1);
        if let Some(m) = srv.mobs.iter_mut().find(|m| m.id == c) {
            stung |= m.hp < mk::max_hp(mk::COW);
            m.pos = Vec3::new(6.0, 200.5, 5.5);
        }
        if let Some(m) = srv.mobs.iter_mut().find(|m| m.id == f) {
            m.pos = Vec3::new(5.5, 200.5, 5.5);
        }
    }
    assert!(stung, "la vache est piquee");
}

/// La fiole d'eau blesse le yūrei ; la foudre tue l'umigame qui laisse un bol ; le lanceur tond le yuki-daruma.
#[test]
fn water_lightning_and_shears() {
    let mut srv = flat();
    let y = spawn(&mut srv, mk::SHADE, Vec3::new(4.5, 200.0, 4.5));
    srv.shatter(Vec3::new(4.5, 200.5, 4.5), shared::potion::stack(items::SPLASH_POTION, shared::potion::WATER), None);
    assert!(srv.mobs.iter().find(|m| m.id == y).is_none_or(|m| m.hp <= mk::max_hp(mk::SHADE) - 1.0), "le yurei est blesse");
    let t = spawn(&mut srv, mk::UMIGAME, Vec3::new(12.5, 200.0, 12.5));
    srv.lightning([12, 200, 12]);
    assert!(mob(&srv, t).hp <= 0.0 && srv.drops.iter().any(|d| d.stack.id == items::BOWL));
    let d = spawn(&mut srv, mk::YUKI_DARUMA, Vec3::new(8.5, 200.0, 2.5));
    assert!(srv.shear_in_front([8, 200, 2]) && mob(&srv, d).daruma.bare);
}

/// Les araignées nées en difficile : deux chances sur cinq de vitesse, puis force, régénération, invisibilité ;
/// l'invisible se cache aux joueurs.
#[test]
fn spiders_are_born_with_their_effect() {
    use shared::effects as fx;
    assert_eq!((0..5).map(kumo::birth_effect).collect::<Vec<_>>(), vec![fx::SPEED, fx::SPEED, fx::STRENGTH, fx::REGENERATION, fx::INVISIBILITY]);
    let mut srv = flat();
    let s = spawn(&mut srv, mk::SPIDER, Vec3::new(4.5, 200.0, 4.5));
    assert_eq!(kumo::shown_state(mob(&srv, s)), Some(0));
    srv.mobs.iter_mut().find(|m| m.id == s).unwrap().fx.add(fx::Effect::new(fx::INVISIBILITY, 0, -1));
    assert_eq!(kumo::shown_state(mob(&srv, s)), Some(1));
}

/// Les robes et les tenues : neuf robes d'ōkami, la tenue du villageois dans son état, les articles du marchand.
#[test]
fn robes_outfits_and_wares() {
    assert_eq!(mk::OKAMI_VARIANTS, 9);
    let mut f = crate::village::Folk::of(shared::trade::FARMER, 1);
    f.set_vtype(shared::trade::VT_SNOW);
    assert_eq!((f.state() >> 8) & 7, shared::trade::VT_SNOW as i16);
    let wares: Vec<shared::items::Id> = shared::trade::trader_pools().iter().flatten().filter_map(|d| match d.gen {
        shared::trade::Gen::Sell(_, id, _) => Some(id),
        _ => None,
    }).collect();
    assert!(wares.contains(&(shared::kori::AOGORI as shared::items::Id)) && wares.contains(&(shared::umihotaru::UMIHOTARU as shared::items::Id)));
    assert!(wares.contains(&(shared::sango::block(shared::sango::Form::Block, 0, false) as shared::items::Id)));
}
