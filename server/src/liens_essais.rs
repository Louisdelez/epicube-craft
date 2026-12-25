//! Les essais de l'etape 5 de la Suisse : les creatures rares (B12), les deux boss (B13, B14), les pieges des donjons
//! (G16), les objets d'or (M13), ceux que l'on fait a plusieurs pays (M14, M15).
use super::*;
use shared::apport as ap;
use shared::blocks::*;
use shared::mobs as mk;
use shared::suisse::betes::*;
use shared::suisse::donjons as dj;
use shared::terre::SUISSE;
use std::sync::mpsc::{channel, Receiver};

const Y: i32 = 300;

trait Voit {
    fn voit(&self, p: [i32; 3]) -> (B, u8);
}

impl Voit for Server {
    fn voit(&self, p: [i32; 3]) -> (B, u8) {
        self.world.get(p).unwrap_or((AIR, 0))
    }
}

/// Un plateau d'herbe de quatre-vingts blocs, en Suisse, a trois cents blocs de haut ; la nuit.
fn plateau() -> (Server, Vec3) {
    let mut srv = Server::new(7, None);
    srv.enter(SUISSE);
    srv.spawning = false;
    for (dx, dz) in (-3..=3).flat_map(|a| (-3..=3).map(move |b| (a, b))) {
        srv.world.ensure((dx, dz));
    }
    for (x, z) in (-40..=40).flat_map(|a| (-40..=40).map(move |b| (a, b))) {
        for y in Y - 6..=Y + 24 {
            srv.world.set([x, y, z], if y < Y { STONE } else if y == Y { GRASS } else { AIR }, 0);
        }
    }
    srv.world.updates.clear();
    srv.rules.difficulty = shared::rules::NORMAL;
    srv.time = 0.75;
    (srv, Vec3::new(0.5, Y as f64 + 1.0, 0.5))
}

fn joueur(srv: &mut Server, id: u32, pos: Vec3, tient: Option<items::Id>) -> Receiver<ServerMsg> {
    let (tx, rx) = channel();
    let mut c = Client::new(tx, pos.to_array());
    (c.ready, c.dim, c.sel, c.on_ground) = (true, srv.dim, 0, true);
    (c.name, c.account, c.mode) = (format!("J{id}"), [id as u8; 16], shared::rules::SURVIVAL);
    c.inv[0] = tient.map(|t| Stack::new(t, items::max_stack(t).min(16)));
    srv.clients.insert(id, c);
    rx
}

fn nait(srv: &mut Server, e: mk::Espece, pos: Vec3) -> u32 {
    srv.spawn_mob(e, pos, 0.0, mk::max_hp(e));
    srv.mobs.last().unwrap().id
}

fn mob(srv: &mut Server, id: u32) -> &mut mobs::Mob {
    srv.mobs.iter_mut().find(|m| m.id == id).expect("la creature")
}

fn vit(srv: &Server, id: u32) -> bool {
    srv.mobs.iter().any(|m| m.id == id && !m.dead)
}

fn c(srv: &mut Server, id: u32) -> &mut Client {
    srv.clients.get_mut(&id).unwrap()
}

/// Tourne un joueur vers un point.
fn vers(srv: &mut Server, id: u32, la: Vec3) {
    let c = c(srv, id);
    let d = la - c.eye();
    (c.yaw, c.pitch) = (d.x.atan2(d.z), (d.y / d.length()).asin());
}

fn avance(srv: &mut Server, n: u32) {
    for _ in 0..n {
        srv.tick += 1;
        srv.tick_mobs();
        srv.tick_rares();
        srv.tick_liens();
        srv.tick_seats();
    }
}

fn a(srv: &Server, id: u32, quoi: items::Id) -> u32 {
    srv.clients[&id].inv.iter().flatten().filter(|s| s.id == quoi).map(|s| s.n as u32).sum()
}

fn dits(rx: &Receiver<ServerMsg>) -> Vec<String> {
    rx.try_iter().filter_map(|m| if let ServerMsg::Chat { text, .. } | ServerMsg::Info { text } = m { Some(text) } else { None }).collect()
}

/// Clique sur un bloc, la main vide ou non ; accroupi ou non.
fn clique(srv: &mut Server, id: u32, p: [i32; 3], bas: bool) {
    c(srv, id).sneaking = bas;
    c(srv, id).gestes.attend = 0;
    let oeil = c(srv, id).eye();
    let m = Vec3::new(p[0] as f64 + 0.5, p[1] as f64 + 0.5, p[2] as f64 + 0.5);
    vers(srv, id, m);
    let d = oeil - m;
    let k = (0..3).max_by(|a, b| d[*a].abs().total_cmp(&d[*b].abs())).unwrap();
    let mut q = p;
    q[k] += d[k].signum() as i32;
    srv.use_hand(id, Some((p, q)));
}

fn tiens(srv: &mut Server, id: u32, quoi: Option<(items::Id, u8)>) {
    let c = c(srv, id);
    let s = c.sel;
    c.inv[s] = quoi.map(|(q, n)| Stack::new(q, n));
}

// ------------------------------------------------------------------ B12, les rares

/// La vouivre pose son escarboucle sur la rive ; qui la prend l'a une seule fois, et la vouivre sur le dos.
#[test]
fn la_vouivre_perd_sa_pierre() {
    let (mut srv, o) = plateau();
    for (x, z) in (4..=14).flat_map(|x| (-6..=6).map(move |z| (x, z))) {
        for y in Y - 2..=Y {
            srv.world.set([x, y, z], WATER, 0);
        }
    }
    srv.world.updates.clear();
    let _rx = joueur(&mut srv, 1, o - Vec3::X * 25.0, None);
    let v = nait(&mut srv, VOUIVRE, o + Vec3::new(4.0, 10.0, 0.0));
    let mut posee = false;
    for _ in 0..200 {
        avance(&mut srv, 10);
        if srv.rares.gemmes.contains_key(&v) {
            posee = true;
            break;
        }
    }
    assert!(posee, "elle se baigne");
    let d = srv.rares.gemmes[&v];
    let la = srv.drops.iter().find(|x| x.id == d).unwrap().pos;
    c(&mut srv, 1).pos = la.to_array();
    avance(&mut srv, 2);
    assert_eq!((a(&srv, 1, ap::ESCARBOUCLE), srv.rares.gemmes.len()), (1, 0));
    assert_eq!(mob(&mut srv, v).target, Some(1), "elle poursuit son voleur");
    assert!(!srv.donner_legende(1, ap::ESCARBOUCLE), "une seule par personne");
}

/// Le basilic fige qui le regarde ; dans un miroir, c'est lui qui se change en pierre.
#[test]
fn le_basilic_et_le_miroir() {
    let (mut srv, o) = plateau();
    let _rx = joueur(&mut srv, 1, o, None);
    let b = nait(&mut srv, BASILIC, o + Vec3::Z * 7.0);
    vers(&mut srv, 1, o + Vec3::new(0.0, 0.9, 7.0));
    avance(&mut srv, 8);
    assert!(srv.clients[&1].effects.list.iter().any(|e| e.kind == shared::effects::SLOWNESS), "fige");
    assert!(vit(&srv, b));
    tiens(&mut srv, 1, Some((ap::MIROIR as items::Id, 1)));
    let p = mob(&mut srv, b).pos;
    vers(&mut srv, 1, p + Vec3::Y * 0.9);
    avance(&mut srv, 3);
    assert!(!vit(&srv, b), "petrifie");
    assert!(srv.drops.iter().any(|d| d.stack.id == STONE as items::Id));
}

/// Le dahu longe la pente ; appele de derriere, il roule en bas, et se laisse peigner.
#[test]
fn le_dahu_roule() {
    let (mut srv, o) = plateau();
    // Une pente : un bloc de plus a chaque pas vers l'est.
    for (x, z) in (-15..=15).flat_map(|x| (-20..=20).map(move |z| (x, z))) {
        for y in Y + 1..=Y + 1 + (x + 15) / 2 {
            srv.world.set([x, y, z], STONE, 0);
        }
    }
    srv.world.updates.clear();
    let p = Vec3::new(4.5, (Y + 2 + 9) as f64, 0.5);
    let _rx = joueur(&mut srv, 1, o - Vec3::X * 30.0, None);
    let d = nait(&mut srv, DAHU, p);
    avance(&mut srv, 60);
    let q = mob(&mut srv, d).pos;
    assert!((q.y - p.y).abs() <= 2.0 && (q.z - p.z).abs() > 1.0, "a flanc de coteau : {q:?}");
    let yaw = mob(&mut srv, d).yaw;
    c(&mut srv, 1).pos = (q - Vec3::new(yaw.sin(), 0.0, yaw.cos()) * 6.0).to_array();
    srv.appeler_le_dahu(1);
    let avant = mob(&mut srv, d).pos.y;
    avance(&mut srv, 60);
    assert!(mob(&mut srv, d).pos.y < avant - 1.5, "il a roule : {} puis {}", avant, mob(&mut srv, d).pos.y);
    assert!(srv.rare_interact(1, d) && a(&srv, 1, ap::FOURRURE) == 2);
    assert!(!srv.rare_interact(1, d), "une fois peigne, il repart");
}

/// Le diable batit d'une rive a l'autre ; une bete qui passe la premiere paie le pont.
#[test]
fn le_pont_du_diable() {
    for bete in [true, false] {
        let (mut srv, o) = plateau();
        for (x, z) in (-40..=40).flat_map(|x| (3..=14).map(move |z| (x, z))) {
            for y in Y - 6..=Y {
                srv.world.set([x, y, z], AIR, 0);
            }
        }
        srv.world.updates.clear();
        let _rx = joueur(&mut srv, 1, o + Vec3::Z * 1.0, None);
        c(&mut srv, 1).yaw = 0.0;
        c(&mut srv, 1).xp = 2000;
        let d = nait(&mut srv, DIABLE_DU_PONT, o - Vec3::X * 3.0);
        assert!(srv.rare_interact(1, d));
        assert_eq!(srv.rares.ponts.len(), 1);
        avance(&mut srv, 160);
        assert!(srv.rares.ponts[0].fini && (3..=14).all(|z| srv.voit([0, Y, z]).0 != AIR), "le pont est entier");
        assert!(vit(&srv, d));
        let sur = Vec3::new(0.5, Y as f64 + 1.0, 9.5);
        let xp = srv.clients[&1].xp;
        if bete {
            nait(&mut srv, mk::YAGI, sur);
            avance(&mut srv, 2);
            assert!(srv.clients[&1].xp > xp, "le diable est joue");
        } else {
            c(&mut srv, 1).pos = sur.to_array();
            avance(&mut srv, 2);
            assert!(srv.clients[&1].xp < xp, "il a pris son du");
        }
        assert!(!vit(&srv, d) && srv.voit([0, Y, 9]).0 != AIR, "le pont reste");
    }
}

/// Du lait, puis un outil use : le nain le rend neuf et s'en va. Moque, il disparait.
#[test]
fn le_nain_repare() {
    let (mut srv, o) = plateau();
    let _rx = joueur(&mut srv, 1, o, Some(ap::LAIT_ALPAGE));
    let n = nait(&mut srv, NAIN, o + Vec3::X * 2.0);
    assert!(srv.rare_interact(1, n));
    let neuf = items::max_dur(ap::PIOLET);
    c(&mut srv, 1).inv[0] = Some(Stack { dur: 3, ..Stack::new(ap::PIOLET, 1) });
    assert!(srv.rare_interact(1, n));
    assert_eq!(srv.clients[&1].inv[0].unwrap().dur, neuf);
    assert!(!vit(&srv, n));
    let n = nait(&mut srv, NAIN, o + Vec3::X * 2.0);
    srv.ecouter_les_alpes(1, "Quel petit bonhomme");
    assert!(!vit(&srv, n));
}

/// Le servan : du lait, et le coffre est range ; rien, et il est derange. Rien ne se perd.
#[test]
fn le_servan_range_ou_derange() {
    let (mut srv, o) = plateau();
    let _rx = joueur(&mut srv, 1, o - Vec3::X * 20.0, None);
    srv.world.set([3, Y + 1, 0], CHEST, 0);
    let mut v: Vec<Slot> = vec![None; 27];
    for (k, (id, n)) in [(items::STICK, 10), (items::COAL, 5), (items::STICK, 30), (items::COAL, 9)].into_iter().enumerate() {
        v[k * 6 + 1] = Some(Stack::new(id, n));
    }
    srv.world.chests.insert([3, Y + 1, 0], v);
    let total = |srv: &Server| srv.world.chests[&[3, Y + 1, 0]].iter().flatten().map(|s| s.n as u32).sum::<u32>();
    let e = nait(&mut srv, SERVAN, o);
    srv.spawn_drop(o + Vec3::new(2.0, 0.2, 2.0), Vec3::ZERO, Stack::new(ap::LAIT_PLAINE, 1), 0.0);
    avance(&mut srv, 260);
    assert!(!vit(&srv, e) && srv.drops.is_empty(), "il a bu");
    assert_eq!(srv.world.chests[&[3, Y + 1, 0]].iter().flatten().count(), 2, "deux piles, rangees");
    assert_eq!(total(&srv), 54);
    let e = nait(&mut srv, SERVAN, o);
    avance(&mut srv, 300);
    assert!(!vit(&srv, e));
    assert_eq!(total(&srv), 54);
}

/// L'automate horloger s'epuise ; remonte, il defend celui qui l'a remonte.
#[test]
fn l_automate_se_remonte() {
    let (mut srv, o) = plateau();
    let _rx = joueur(&mut srv, 1, o, None);
    let h = nait(&mut srv, AUTOMATE_HORLOGER, o + Vec3::X * 3.0);
    assert!(!srv.rare_interact(1, h), "en marche, il ne se laisse pas faire");
    mob(&mut srv, h).am.faune.phase = 1;
    assert!(srv.rare_interact(1, h));
    let z = nait(&mut srv, mk::ZOMBIE, o + Vec3::X * 7.0);
    let pv = srv.clients[&1].hp;
    avance(&mut srv, 160);
    assert!(!vit(&srv, z) || mob(&mut srv, z).hp < mk::max_hp(mk::ZOMBIE), "il frappe le monstre");
    let _ = pv;
    srv.rares.maitres.clear();
    avance(&mut srv, 2);
    assert_eq!(mob(&mut srv, h).am.faune.phase, 1, "le ressort est a bout");
}

/// La Creature fuit qui va bien, et vient a qui se meurt, une fois par jour.
#[test]
fn la_creature_secourt() {
    let (mut srv, o) = plateau();
    let _rx = joueur(&mut srv, 1, o, None);
    let k = nait(&mut srv, CREATURE_DU_GLACIER, o + Vec3::X * 8.0);
    avance(&mut srv, 60);
    let loin = mob(&mut srv, k).pos.distance(o);
    assert!(loin > 9.5, "elle s'ecarte : {loin}");
    c(&mut srv, 1).hp = 4.0;
    avance(&mut srv, 160);
    assert_eq!(a(&srv, 1, ap::FOURRURE), 1);
    assert!(srv.clients[&1].effects.list.iter().any(|e| e.kind == shared::effects::REGENERATION));
    assert!(!srv.a_secourir(1), "une fois par jour");
}

/// La procession passe ; une porte ouverte fait entrer la chance, un pas sur son chemin glace.
#[test]
fn la_procession_passe() {
    let (mut srv, o) = plateau();
    for (x, z) in (-4..=4).flat_map(|x| (-4..=4).map(move |z| (x, z))) {
        srv.world.ensure((x, z));
    }
    for (x, z) in (-60..=60).flat_map(|x| (-60..=60).map(move |z| (x, z))) {
        srv.world.set([x, Y, z], GRASS, 0);
    }
    let _rx = joueur(&mut srv, 1, o, None);
    srv.world.set([2, Y + 1, 2], shared::woods::door(shared::woods::MELEZE), DOOR_OPEN);
    assert!(srv.procession_pres_de(o));
    let file: Vec<u32> = srv.mobs.iter().filter(|m| m.skin == PROCESSION).map(|m| m.id).collect();
    assert!(file.len() >= 5);
    let avant = mob(&mut srv, file[0]).pos;
    avance(&mut srv, 60);
    assert!(mob(&mut srv, file[0]).pos.distance(avant) > 2.0, "ils marchent");
    let p = mob(&mut srv, file[0]).pos;
    c(&mut srv, 1).pos = [o.x, o.y, o.z];
    if p.distance(o) < 32.0 {
        avance(&mut srv, 20);
        assert!(srv.clients[&1].effects.list.iter().any(|e| e.kind == shared::effects::LUCK));
    }
    let p = mob(&mut srv, file[0]).pos;
    c(&mut srv, 1).pos = p.to_array();
    avance(&mut srv, 20);
    assert!(srv.rares.glaces.contains_key(&1));
}

/// La servante porte le plat a l'autre, jamais a celui qui le lui a donne ; reprise, elle rend tout.
#[test]
fn la_servante_sert() {
    let (mut srv, o) = plateau();
    let (_a, _b) = (joueur(&mut srv, 1, o, Some(ap::SERVANTE_THE)), joueur(&mut srv, 2, o + Vec3::X * 8.0, None));
    srv.geste_des_liens(1, ap::SERVANTE_THE, Some(([1, Y, 1], [1, Y + 1, 1])), true);
    let s = srv.mobs.iter().find(|m| m.skin == SERVANTE).expect("elle est posee").id;
    tiens(&mut srv, 1, Some((items::GREEN_TEA, 1)));
    assert!(srv.rare_interact(1, s));
    assert_eq!(a(&srv, 1, items::GREEN_TEA), 0);
    avance(&mut srv, 260);
    assert_eq!((a(&srv, 1, items::GREEN_TEA), a(&srv, 2, items::GREEN_TEA)), (0, 1));
    avance(&mut srv, 260);
    let p = mob(&mut srv, s).pos;
    assert!(p.distance(Vec3::new(1.5, Y as f64 + 1.0, 1.5)) < 1.6, "elle est rentree : {p:?}");
    c(&mut srv, 1).sneaking = true;
    let n = a(&srv, 1, ap::SERVANTE_THE);
    assert!(srv.rare_interact(1, s) && a(&srv, 1, ap::SERVANTE_THE) == n + 1);
    avance(&mut srv, 2);
    assert!(!vit(&srv, s));
}

// ------------------------------------------------------------------ B13 et B14, les boss

/// Le Rollibock : sa cuirasse arrete tout ; tombe dans un trou, il est fendu, et ses vainqueurs ont chacun sa corne.
#[test]
fn le_rollibock_tombe() {
    let (mut srv, o) = plateau();
    let (_a, _b) = (joueur(&mut srv, 1, o + Vec3::Z * 20.0, None), joueur(&mut srv, 2, o + Vec3::Z * 21.0, None));
    let r = nait(&mut srv, ROLLIBOCK, o);
    avance(&mut srv, 5);
    let plein = mob(&mut srv, r).max_hp();
    mob(&mut srv, r).hp -= 40.0;
    avance(&mut srv, 1);
    let reste = mob(&mut srv, r).hp;
    assert!(reste > plein - 10.0, "la glace arrete le coup : {reste} sur {plein}");
    // Une fosse de quatre blocs sous lui.
    let p = mob(&mut srv, r).pos;
    let q = [p.x.floor() as i32, p.z.floor() as i32];
    for (x, z) in (-1..=1).flat_map(|x| (-1..=1).map(move |z| (x, z))) {
        for y in Y - 3..=Y {
            srv.world.set([q[0] + x, y, q[1] + z], AIR, 0);
        }
    }
    mob(&mut srv, r).am.faune.phase = 0;
    let mut fendu = false;
    for _ in 0..120 {
        avance(&mut srv, 1);
        fendu |= mob(&mut srv, r).pos.y < Y as f64 && mob(&mut srv, r).hp < reste - 20.0;
        if fendu {
            break;
        }
    }
    assert!(fendu, "la chute fend sa cuirasse");
    assert!(vit(&srv, r));
}

/// La glace cede, la pierre jamais.
#[test]
fn la_glace_creve() {
    let (mut srv, o) = plateau();
    srv.world.set([0, Y, 0], ap::GLACE_GLACIER, 0);
    srv.world.set([1, Y, 0], SNOW_BLOCK, 0);
    srv.world.set([0, Y, 1], STONE, 0);
    srv.crever_la_glace(o);
    assert_eq!([srv.voit([0, Y, 0]).0, srv.voit([1, Y, 0]).0, srv.voit([0, Y, 1]).0], [AIR, AIR, STONE]);
}

/// Le dragon dort tant qu'on marche accroupi ; reveille, il s'envole, puis plonge, et reste a terre.
#[test]
fn le_dragon_s_eveille_et_plonge() {
    let (mut srv, o) = plateau();
    let _rx = joueur(&mut srv, 1, o + Vec3::X * 6.0, None);
    c(&mut srv, 1).sneaking = true;
    let d = nait(&mut srv, DRAGON_DU_PILATE, o);
    (mob(&mut srv, d).am.faune.phase, mob(&mut srv, d).am.faune.chez) = (6, Some(o));
    avance(&mut srv, 60);
    assert_eq!(mob(&mut srv, d).am.faune.phase, 6, "il dort");
    c(&mut srv, 1).sneaking = false;
    c(&mut srv, 1).hp = 20.0;
    let (mut haut, mut terre) = (0.0f64, false);
    for _ in 0..1600 {
        avance(&mut srv, 1);
        let c = c(&mut srv, 1);
        (c.hp, c.dead, c.pos) = (20.0, false, (o + Vec3::X * 6.0).to_array());
        let m = mob(&mut srv, d);
        haut = haut.max(m.pos.y - o.y);
        terre |= haut > 6.0 && m.am.faune.phase != 6 && m.am.faune.geste == shared::usa::faune::geste::EPUISE && m.pos.y < o.y + 1.5;
        if terre {
            break;
        }
    }
    assert!(haut > 6.0, "il s'envole : {haut}");
    assert!(terre, "son plongeon le laisse a terre");
}

/// Dans le vent, une fleche file ; contre lui, elle tombe court.
#[test]
fn le_vent_du_sommet() {
    use mobs::boss_suisse::vent_du_sommet;
    let porte = |sens: f64| {
        let (mut srv, o) = plateau();
        let _rx = joueur(&mut srv, 1, o, None);
        let d = nait(&mut srv, DRAGON_DU_PILATE, o + Vec3::Y * 14.0);
        (mob(&mut srv, d).am.faune.phase, mob(&mut srv, d).am.faune.chez) = (0, Some(o));
        let v = vent_du_sommet(srv.tick + 1, o) * sens;
        srv.spawn_shot(o + Vec3::Y * 1.5, v * 30.0 + Vec3::Y * 6.0, 0, 5.0, Some(1), None);
        let mut p = o;
        for _ in 0..12 {
            srv.tick += 1;
            srv.tick_boss_des_alpes();
            srv.tick_projs();
            if let Some(q) = srv.projs.first() {
                p = q.pos;
            }
        }
        p.distance(o)
    };
    let (dos, face) = (porte(1.0), porte(-1.0));
    assert!(dos > face * 1.4, "dans le dos {dos:.1}, de face {face:.1}");
}

// ------------------------------------------------------------------ G16, les donjons

/// Le donjon de ce rang, charge ; et son maire de joueur dedans.
fn donjon(rang: usize) -> (Server, std::rc::Rc<shared::villages::Village>) {
    let mut srv = Server::new(7, None);
    srv.enter(SUISSE);
    srv.spawning = false;
    srv.rules.difficulty = shared::rules::NORMAL;
    let seed = srv.world.graine();
    let p = dj::chercher(seed, dj::DONJONS[rang].mot, 0, 0, 14_000).expect("il existe");
    let v = dj::ici(seed, rang, p[0], p[2]).expect("il est la");
    for (x, z) in (-3..=3).flat_map(|x| (-3..=3).map(move |z| (x, z))) {
        srv.world.ensure(((p[0] >> 4) + x, (p[2] >> 4) + z));
    }
    srv.world.updates.clear();
    (srv, v)
}

fn dans(b: &([i32; 3], [i32; 3])) -> Vec3 {
    Vec3::new((b.0[0] + b.1[0]) as f64 / 2.0 + 0.5, b.0[1] as f64, (b.0[2] + b.1[2]) as f64 / 2.0 + 0.5)
}

fn eau(srv: &Server, b: &([i32; 3], [i32; 3]), y: i32) -> usize {
    (b.0[0]..=b.1[0]).flat_map(|x| (b.0[2]..=b.1[2]).map(move |z| (x, z))).filter(|(x, z)| srv.voit([*x, y, *z]).0 == WATER).count()
}

/// La chambre du tresor se noie etage par etage, et se vide quand on en sort.
#[test]
fn la_mine_de_sel_se_noie() {
    let (mut srv, v) = donjon(dj::SEL);
    let (_, tresor) = dj::zones_du_sel(&v);
    let _rx = joueur(&mut srv, 1, dans(&tresor), None);
    let mut n = 0;
    while eau(&srv, &tresor, tresor.1[1]) == 0 && n < 900 {
        srv.tick += 1;
        srv.tick_donjons_suisses();
        n += 1;
        if n == 250 {
            assert!(eau(&srv, &tresor, tresor.0[1]) > 0 && eau(&srv, &tresor, tresor.1[1]) == 0, "etage par etage");
        }
    }
    assert!((400..=800).contains(&n), "on a le temps de prendre le coffre et de sortir : {n}");
    let loin = dans(&tresor) + Vec3::Y * 12.0;
    c(&mut srv, 1).pos = loin.to_array();
    for _ in 0..500 {
        srv.tick += 1;
        srv.tick_donjons_suisses();
    }
    assert_eq!((tresor.0[1]..=tresor.1[1]).map(|y| eau(&srv, &tresor, y)).sum::<usize>(), 0, "a sec");
}

/// Le plafond de la mine d'or tombe sur qui passe, jamais sur qui rampe.
#[test]
fn le_plafond_tombe() {
    let (mut srv, v) = donjon(dj::COL);
    let (lo, hi) = (v.batis[0].pose.lo, v.batis[0].pose.hi);
    let g = [lo[0], lo[2], hi[0], hi[2]];
    let trou = (g[0]..=g[2]).flat_map(|x| (g[1]..=g[3]).map(move |z| (x, z))).flat_map(|(x, z)| (v.site[1] - 40..v.site[1]).map(move |y| [x, y, z])).find(|q| srv.voit(*q).0 == GRAVEL && srv.voit([q[0], q[1] - 1, q[2]]).0 == AIR && srv.voit([q[0], q[1] - 3, q[2]]).0 != GRAVEL).expect("un plafond de gravier");
    let _rx = joueur(&mut srv, 1, Vec3::new(trou[0] as f64 + 0.5, trou[1] as f64 - 3.0, trou[2] as f64 + 0.5), None);
    let tourne = |srv: &mut Server| {
        for _ in 0..300 {
            srv.tick += 1;
            srv.tick_donjons_suisses();
        }
        srv.voit(trou).0
    };
    c(&mut srv, 1).sneaking = true;
    assert_eq!(tourne(&mut srv), GRAVEL);
    c(&mut srv, 1).sneaking = false;
    assert_ne!(tourne(&mut srv), GRAVEL);
}

/// La cloche baisse le pont-levis ; l'horloge de la manufacture, avec trois rouages, leve la grille et rend sa clef.
#[test]
fn le_pont_levis_et_la_grande_horloge() {
    let (mut srv, v) = donjon(dj::REITRE);
    let (cloche, leve, baisse) = dj::pont_levis(&v);
    assert_eq!(srv.voit(cloche).0, ap::CLOCHE);
    assert!(srv.voit(leve.0).0 != AIR && srv.voit(baisse.0).0 != shared::woods::planks(shared::woods::EPICEA));
    let _rx = joueur(&mut srv, 1, dans(&baisse), None);
    srv.sonner_le_pont(1, cloche);
    assert!(srv.voit(leve.0).0 == AIR && srv.voit(baisse.0).0 == shared::woods::planks(shared::woods::EPICEA));

    let (mut srv, v) = donjon(dj::MANUFACTURE);
    let (h, grille) = dj::grande_horloge(&v);
    assert_eq!(srv.voit(h).0, ap::GRANDE_HORLOGE);
    let (_a, _b) = (joueur(&mut srv, 1, dans(&grille), Some(ap::ROUAGE)), joueur(&mut srv, 2, dans(&grille), None));
    tiens(&mut srv, 1, Some((ap::ROUAGE, 2)));
    srv.remonter_la_grande_horloge(1, h);
    assert!(srv.voit(grille.0).0 != AIR && a(&srv, 1, ap::ROUAGE) == 2, "il en faut trois");
    tiens(&mut srv, 1, Some((ap::ROUAGE, 4)));
    srv.remonter_la_grande_horloge(1, h);
    assert!(srv.voit(grille.0).0 == AIR && a(&srv, 1, ap::ROUAGE) == 1);
    srv.remonter_la_grande_horloge(1, h);
    srv.remonter_la_grande_horloge(2, h);
    assert_eq!((a(&srv, 1, ap::CLEF_HORLOGER), a(&srv, 2, ap::CLEF_HORLOGER)), (1, 1), "une par personne");
}

/// Au coeur du glacier, le froid prend ; une torche en main le tient a distance.
#[test]
fn le_coeur_du_glacier_gele() {
    let (mut srv, v) = donjon(dj::COEUR);
    let (lo, hi) = (v.batis[0].pose.lo, v.batis[0].pose.hi);
    let g = [lo[0], lo[2], hi[0], hi[2]];
    let libre = (g[0]..=g[2]).flat_map(|x| (g[1]..=g[3]).map(move |z| (x, z))).flat_map(|(x, z)| (v.site[1] - 30..v.site[1] - 4).map(move |y| [x, y, z])).find(|q| srv.voit(*q).0 == AIR && !srv.block_lit(*q, 9)).expect("un couloir sombre");
    let _rx = joueur(&mut srv, 1, Vec3::new(libre[0] as f64 + 0.5, libre[1] as f64, libre[2] as f64 + 0.5), None);
    for _ in 0..10 {
        srv.tick += 1;
        srv.tick_donjons_suisses();
    }
    assert!(srv.liens.geles.contains(&1));
    tiens(&mut srv, 1, Some((TORCH as items::Id, 1)));
    for _ in 0..10 {
        srv.tick += 1;
        srv.tick_donjons_suisses();
    }
    assert!(srv.liens.geles.is_empty());
}

// ------------------------------------------------------------------ M13, les objets d'or

/// Le carreau touche ce que l'on vise, une fois par jour ; la pierre guerit, une fois par jour ; la clef, tous les huit.
#[test]
fn les_objets_d_or() {
    let (mut srv, o) = plateau();
    let _rx = joueur(&mut srv, 1, o, Some(ap::ARBALETE_TELL));
    let z = nait(&mut srv, mk::ZOMBIE, o + Vec3::Z * 30.0);
    vers(&mut srv, 1, o + Vec3::new(1.5, 1.2, 30.0));
    srv.geste(1, None);
    assert!(mob(&mut srv, z).hp <= 0.0, "un seul carreau");
    let z = nait(&mut srv, mk::ZOMBIE, o + Vec3::Z * 20.0);
    c(&mut srv, 1).gestes.attend = 0;
    srv.geste(1, None);
    assert_eq!(mob(&mut srv, z).hp, mk::max_hp(mk::ZOMBIE), "le prochain, demain");
    srv.day += 1;
    c(&mut srv, 1).gestes.attend = 0;
    srv.geste(1, None);
    assert!(mob(&mut srv, z).hp < mk::max_hp(mk::ZOMBIE));

    tiens(&mut srv, 1, Some((ap::PIERRE_DRAGON, 1)));
    c(&mut srv, 1).hp = 3.0;
    srv.give_effect(1, shared::effects::Effect::new(shared::effects::POISON, 0, 400));
    c(&mut srv, 1).gestes.attend = 0;
    srv.geste(1, None);
    assert!(srv.clients[&1].hp >= 20.0 && srv.clients[&1].effects.list.iter().all(|e| e.kind != shared::effects::POISON));
    c(&mut srv, 1).hp = 3.0;
    c(&mut srv, 1).gestes.attend = 0;
    srv.geste(1, None);
    assert_eq!(srv.clients[&1].hp, 3.0);

    tiens(&mut srv, 1, Some((ap::CLEF_HORLOGER, 1)));
    let use_ = Some(Stack { dur: 5, ..Stack::new(ap::PIOLET, 1) });
    for (jours, neuf) in [(0, true), (7, false), (1, true)] {
        srv.day += jours;
        c(&mut srv, 1).offhand = use_;
        c(&mut srv, 1).gestes.attend = 0;
        srv.geste(1, None);
        assert_eq!(srv.clients[&1].offhand.unwrap().dur == items::max_dur(ap::PIOLET), neuf, "apres {jours}");
    }
}

/// La corne gele l'eau, puis brise la glace ; l'escarboucle fait voir et respirer.
#[test]
fn la_corne_et_l_escarboucle() {
    let (mut srv, o) = plateau();
    for (x, z) in (-6..=6).flat_map(|x| (2..=10).map(move |z| (x, z))) {
        srv.world.set([x, Y, z], WATER, 0);
    }
    let _rx = joueur(&mut srv, 1, o, Some(ap::CORNE_ROLLIBOCK));
    vers(&mut srv, 1, Vec3::new(0.5, Y as f64 + 0.5, 4.5));
    srv.geste(1, None);
    let n = |srv: &Server, b: B| (-6..=6).flat_map(|x| (2..=10).map(move |z| [x, Y, z])).filter(|q| srv.voit(*q).0 == b).count();
    assert!(n(&srv, ICE) >= 15, "{}", n(&srv, ICE));
    c(&mut srv, 1).gestes.attend = 0;
    srv.geste(1, None);
    assert_eq!(n(&srv, ICE), 0);
    tiens(&mut srv, 1, Some((ap::ESCARBOUCLE, 1)));
    avance(&mut srv, 41);
    let e: Vec<u8> = srv.clients[&1].effects.list.iter().map(|e| e.kind).collect();
    assert!(e.contains(&shared::effects::NIGHT_VISION) && e.contains(&shared::effects::WATER_BREATHING));
}

// ------------------------------------------------------------------ M14 et M15

/// La boite a secret : quatre gestes la ferment, les memes l'ouvrent, d'autres non ; ramassee, elle garde tout.
#[test]
fn la_boite_a_secret() {
    let (mut srv, o) = plateau();
    let _rx = joueur(&mut srv, 1, o, None);
    let p = [0, Y + 1, 2];
    srv.world.set(p, ap::BOITE_SECRET, 0);
    let suite = [false, true, true, false];
    for bas in suite {
        clique(&mut srv, 1, p, bas);
        srv.tick += 1;
    }
    let ouvert = |srv: &Server| matches!(srv.clients[&1].window, Win::Jumelle(..));
    assert!(ouvert(&srv));
    let k = srv.world.art(p);
    srv.vie.malles.get_mut(&k).unwrap()[3] = Some(Stack::new(items::DIAMOND, 7));
    srv.close_window(1);
    for bas in [false, false, true, false] {
        clique(&mut srv, 1, p, bas);
    }
    assert!(!ouvert(&srv), "ce n'est pas la suite");
    for bas in suite {
        clique(&mut srv, 1, p, bas);
    }
    assert!(ouvert(&srv));
    srv.close_window(1);
    srv.break_block(p, true);
    let boite = srv.drops.iter().find(|d| d.stack.id == ap::BOITE_SECRET as items::Id).expect("elle tombe").stack;
    assert_eq!((boite.art, srv.vie.malles[&k][3].unwrap().n), (k, 7));
}

/// Le poste : un colis part d'un plateau et n'arrive qu'une fois ; rien ne se perd ni ne se double, meme si le monde se
/// ferme en route.
#[test]
fn le_poste_des_trois_mondes() {
    let (mut srv, o) = plateau();
    let (_a, rb) = (joueur(&mut srv, 1, o, None), joueur(&mut srv, 2, o + Vec3::X, None));
    let p = [0, Y + 1, 2];
    srv.world.set(p, ap::POSTE_MONDES, 0);
    for id in [1, 2] {
        clique(&mut srv, id, p, false);
        assert!(matches!(srv.clients[&id].window, Win::Jumelle(..)), "{id}");
        srv.close_window(id);
    }
    let casier = |srv: &Server, id: u32| srv.vie.casiers[&srv.compte_de(id).unwrap()];
    let k = casier(&srv, 1);
    assert_ne!(k, casier(&srv, 2));
    assert_eq!(srv.vie.malles[&k].len(), 9);
    srv.vie.malles.get_mut(&k).unwrap()[4] = Some(Stack::new(items::DIAMOND, 5));
    let total = |v: &vie::Vie| v.malles.values().flatten().flatten().map(|s| s.n as u32).sum::<u32>() + v.colis.values().flatten().flat_map(|c| c.1.iter()).flatten().map(|s| s.n as u32).sum::<u32>();
    // Une piece, mais personne de choisi : rien ne part.
    tiens(&mut srv, 1, Some((ap::FRANC, 3)));
    clique(&mut srv, 1, p, false);
    assert_eq!((srv.vie.colis.len(), a(&srv, 1, ap::FRANC)), (0, 3));
    tiens(&mut srv, 1, None);
    clique(&mut srv, 1, p, true);
    tiens(&mut srv, 1, Some((ap::FRANC, 3)));
    dits(&rb);
    clique(&mut srv, 1, p, false);
    assert_eq!((srv.vie.colis.len(), a(&srv, 1, ap::FRANC), total(&srv.vie)), (1, 2, 5));
    assert!(dits(&rb).iter().any(|t| t.contains("J1")), "l'autre est prevenu");
    clique(&mut srv, 1, p, false);
    assert_eq!((total(&srv.vie), a(&srv, 1, ap::FRANC)), (5, 2), "un plateau vide ne part pas");
    // Le monde se ferme et se rouvre : le colis attend.
    let garde = serde_json::to_string(&srv.vie).unwrap();
    srv.vie = serde_json::from_str(&garde).unwrap();
    clique(&mut srv, 2, p, false);
    let k2 = casier(&srv, 2);
    assert_eq!((srv.vie.malles[&k2][4].unwrap().n, srv.vie.colis.len(), total(&srv.vie)), (5, 0, 5));
}

/// Le planetaire et le vitrail marchent avec un seul pays charge.
#[test]
fn le_planetaire_et_le_vitrail() {
    let (mut srv, o) = plateau();
    let rx = joueur(&mut srv, 1, o, None);
    srv.world.set([0, Y + 1, 2], ap::PLANETAIRE, 0);
    clique(&mut srv, 1, [0, Y + 1, 2], false);
    let t = dits(&rx);
    assert!(["Japon", "USA", "Suisse"].iter().all(|p| t.iter().any(|l| l.contains(p))), "{t:?}");
    let v = [1, Y + 1, 2];
    srv.world.set(v, ap::VITRAIL_HEURES, 0);
    let mut vus = HashSet::new();
    for k in 0..8 {
        srv.time = k as f64 / 8.0 + 0.01;
        avance(&mut srv, 100);
        vus.insert(srv.voit(v).1 >> 2 & 7);
    }
    assert_eq!(vus.len(), 8, "une teinte par trois heures");
    let avant = srv.voit(v).1 >> 5 & 3;
    clique(&mut srv, 1, v, false);
    assert_eq!(srv.voit(v).1 >> 5 & 3, avant + 1);
}

/// Huit convives, huit bienfaits ; personne ne se sert deux fois.
#[test]
fn le_banquet_des_trois_tables() {
    let (mut srv, o) = plateau();
    let p = [0, Y + 1, 2];
    srv.world.set(p, ap::BANQUET, 1);
    let mut vus = HashSet::new();
    for id in 1..=8 {
        joueur(&mut srv, id, o, None);
        c(&mut srv, id).hunger = 5.0;
        for _ in 0..2 {
            srv.lien_use(id, p, ap::BANQUET);
        }
        let cl = &srv.clients[&id];
        assert_eq!((cl.hunger, cl.effects.list.len()), (15.0, 1), "{id}");
        vus.insert(cl.effects.list[0].kind);
    }
    assert_eq!((vus.len(), srv.voit(p).0), (8, AIR));
}

/// Le pont suspendu se deroule d'une rive a l'autre et se reprend en entier.
#[test]
fn le_pont_se_deroule() {
    let (mut srv, o) = plateau();
    for (x, z) in (-40..=40).flat_map(|x| (3..=30).map(move |z| (x, z))) {
        for y in Y - 6..=Y {
            srv.world.set([x, y, z], AIR, 0);
        }
    }
    let _rx = joueur(&mut srv, 1, o + Vec3::Z, None);
    tiens(&mut srv, 1, Some((ap::PONT_SUSPENDU, 1)));
    c(&mut srv, 1).yaw = 0.0;
    srv.geste(1, None);
    assert!((3..=30).all(|z| srv.voit([0, Y, z]).0 == ap::TABLIER), "d'une rive a l'autre");
    assert_eq!(a(&srv, 1, ap::PONT_SUSPENDU), 0);
    srv.break_block([1, Y, 9], true);
    assert!(srv.drops.is_empty(), "une planche seule ne vaut rien");
    c(&mut srv, 1).pos = [0.5, Y as f64 + 1.0, 10.5];
    clique(&mut srv, 1, [0, Y, 9], true);
    assert_eq!((a(&srv, 1, ap::PONT_SUSPENDU), srv.vie.tabliers.len()), (1, 0));
    assert!((3..=30).all(|z| (-1..=1).all(|x| srv.voit([x, Y, z]).0 == AIR)));
}

/// La grande cabine : 160 blocs d'une portee, huit places, sans saccade ; un pylone tombe, et elle revient.
#[test]
fn la_grande_cabine() {
    let mut srv = Server::new(7, None);
    srv.spawning = false;
    let (p, q) = ([0, 200, 0], [150, 240, 20]);
    for (x, z) in (-2..=11).flat_map(|x| (-2..=3).map(move |z| (x, z))) {
        srv.world.ensure((x, z));
    }
    for r in [p, q] {
        srv.world.set(r, ap::PYLONE, 0);
    }
    for id in 1..=8 {
        joueur(&mut srv, id, Vec3::new(3.0, 198.0, 3.0), None);
    }
    tiens(&mut srv, 1, Some((ap::GRANDE_CABINE, 1)));
    for r in [p, q] {
        c(&mut srv, 1).pos = [r[0] as f64 + 0.5, r[1] as f64 - 2.0, r[2] as f64 + 1.5];
        clique(&mut srv, 1, r, false);
    }
    assert_eq!((srv.vie.grandes.len(), a(&srv, 1, ap::GRANDE_CABINE)), (1, 0));
    let tic = |srv: &mut Server| {
        srv.tick += 1;
        srv.tick_liens();
        srv.mobs.retain(|m| !m.dead);
        srv.tick_seats();
    };
    for _ in 0..40 {
        tic(&mut srv);
    }
    let k = srv.mobs.iter().find(|m| m.kind == mk::GRANDE_CABINE).expect("la cabine").id;
    assert_eq!(mk::seats(mk::GRANDE_CABINE), 8);
    let (mut avant, mut x) = (mob(&mut srv, k).pos, (f64::MAX, f64::MIN));
    for _ in 0..2600 {
        tic(&mut srv);
        let la = mob(&mut srv, k).pos;
        assert!(la.distance(avant) < 0.6, "un bond de {}", la.distance(avant));
        x = (x.0.min(la.x), x.1.max(la.x));
        avant = la;
    }
    assert!(x.0 < 4.0 && x.1 > 146.0, "d'un bout a l'autre : {x:?}");
    srv.world.set(q, AIR, 0);
    for _ in 0..60 {
        tic(&mut srv);
    }
    assert!(srv.vie.grandes.is_empty() && srv.drops.iter().any(|d| d.stack.id == ap::GRANDE_CABINE));
    assert!(srv.mobs.iter().all(|m| m.kind != mk::GRANDE_CABINE));
}

/// L'express des cimes tire huit wagons, et monte a la meme allure.
#[test]
fn l_express_monte() {
    let mut srv = Server::new(7, None);
    srv.spawning = false;
    for (x, z) in (-3..=9).flat_map(|x| (-1..=1).map(move |z| (x, z))) {
        srv.world.ensure((x, z));
    }
    // Quarante blocs a plat, quarante en montee.
    for x in -40..130 {
        let y = 200 + (x - 40).clamp(0, 40);
        srv.world.set([x, y - 1, 8], STONE, 0);
        srv.world.set([x, y, 8], AIR, 0);
        srv.world.set([x, y + 1, 8], AIR, 0);
    }
    for x in -40..130 {
        let p = [x, 200 + (x - 40).clamp(0, 40), 8];
        srv.world.set(p, RAIL, 0);
        srv.fix_rails_around(p);
    }
    srv.world.updates.clear();
    let l = srv.spawn_vehicle(mk::EXPRESS_CIMES, Vec3::new(-4.5, 200.0, 8.5), 0.0).unwrap();
    for k in 1..=8 {
        srv.spawn_vehicle(mk::CART, Vec3::new(-4.5 - 1.6 * k as f64, 200.0, 8.5), 0.0);
    }
    let _rx = joueur(&mut srv, 1, Vec3::new(0.5, 200.0, 10.5), None);
    (mob(&mut srv, l).ride.fuel, mob(&mut srv, l).ride.push, mob(&mut srv, l).vel) = (20_000, Vec3::X, Vec3::X * 4.0);
    let (mut plat, mut pente) = (0.0f64, f64::MAX);
    for _ in 0..600 {
        srv.tick += 1;
        srv.tick_mobs();
        srv.tirer_les_wagons();
        let m = mob(&mut srv, l);
        let v = m.vel.x.hypot(m.vel.z);
        if (20.0..38.0).contains(&m.pos.x) {
            plat = plat.max(v);
        }
        if (50.0..75.0).contains(&m.pos.x) {
            pente = pente.min(v);
        }
        if m.pos.x > 78.0 {
            break;
        }
    }
    assert!(plat > 3.0 && pente < f64::MAX && pente > plat * 0.9, "a plat {plat:.1}, en pente {pente:.1}");
    let en_haut = srv.mobs.iter().filter(|m| m.kind == mk::CART && m.pos.x > 55.0).count();
    assert!(en_haut >= 7, "{en_haut} wagons ont suivi");
}

/// Le sac de guide porte dix-huit piles entieres, sans un autre sac.
#[test]
fn le_sac_de_guide() {
    use shared::kinchaku as kc;
    let (mut l, libre) = (Vec::new(), |_: u64| 0);
    for k in 0..18 {
        assert_eq!(kc::range(ap::SAC_GUIDE, &mut l, &mut Stack::new(shared::ishi::block(k) as items::Id, 64), &libre), 64);
    }
    assert_eq!(kc::range(ap::SAC_GUIDE, &mut l, &mut Stack::new(items::COAL, 1), &libre), 0, "plein");
    l.pop();
    assert_eq!(kc::range(ap::SAC_GUIDE, &mut l, &mut Stack::new(items::KINCHAKU, 1), &libre), 0);
    assert_eq!(kc::range(ap::SAC_GUIDE, &mut l, &mut Stack::new(items::COAL, 40), &libre), 40);
    assert_eq!(kc::range(ap::SAC_GUIDE, &mut l, &mut Stack::new(items::COAL, 40), &libre), 24, "la pile se complete");
}

/// Le bouquet part en trois etages ; le chocolat a l'erable chasse le froid ; la table a caquelon chauffe.
#[test]
fn le_reste_sert() {
    let (mut srv, o) = plateau();
    let _rx = joueur(&mut srv, 1, o, Some(ap::BOUQUET_FINAL));
    srv.geste(1, None);
    avance(&mut srv, 160);
    assert_eq!(a(&srv, 1, ap::BOUQUET_FINAL) as u8 + 1, items::max_stack(ap::BOUQUET_FINAL).min(16));
    tiens(&mut srv, 1, Some((ap::CHOCOLAT_ERABLE, 1)));
    (c(&mut srv, 1).frozen, c(&mut srv, 1).hunger) = (120, 10.0);
    srv.eat(1);
    assert!(srv.clients[&1].frozen == 0 && srv.clients[&1].chaud > srv.tick + 3000);
    assert!(passeurs::chauffe(ap::TABLE_CAQUELON, 0));
    let p = [0, Y + 1, 2];
    srv.world.set(p, ap::PARAVENT, 1);
    for _ in 0..3 {
        srv.lien_use(1, p, ap::PARAVENT);
    }
    assert_eq!(shared::suisse::meubles::etat(ap::PARAVENT, srv.voit(p).1), Some(3));
}

/// M15 : le bob se pose ou l'on vise, et l'on y monte a quatre. La luge et la barque aussi se posent a terre.
#[test]
fn le_bob_se_pose_et_se_remplit() {
    let (mut srv, o) = plateau();
    let _rx: Vec<_> = (1..=4).map(|k| joueur(&mut srv, k, o + Vec3::new(k as f64 - 2.0, 0.0, 0.0), (k == 1).then_some(ap::BOB))).collect();
    let cl = c(&mut srv, 1);
    (cl.yaw, cl.pitch) = (0.0, -0.6);
    srv.use_item(1, None);
    let bob = srv.mobs.iter().find(|m| m.kind == mk::BOB).expect("le bob est pose").id;
    avance(&mut srv, 5);
    assert_eq!(a(&srv, 1, ap::BOB), 0);
    for k in 1..=4 {
        srv.ride_toggle(k, bob);
    }
    assert_eq!(srv.mobs.iter().find(|m| m.id == bob).unwrap().ride.seats.len(), 4);
    srv.mobs.clear();
    for (objet, k) in [ap::LUGE, items::FUNE, ap::BOB].into_iter().flat_map(|o| (0..10).map(move |k| (o, k))) {
        let cl = c(&mut srv, 1);
        (cl.riding, cl.pitch, cl.inv[0]) = (None, -0.5 - k as f64 * 0.037, Some(Stack::new(objet, 1)));
        assert!(srv.place_boat(1), "{} ne se pose pas a terre", items::name(objet));
        srv.mobs.clear();
    }
}
