//! Les panneaux kanban et les ema suspendus, comme les panneaux de Minecraft 26.3 (SignItem, HangingSignItem,
//! StandingAndWallBlockItem, StandingSignBlock, WallSignBlock, CeilingHangingSignBlock, WallHangingSignBlock,
//! SignBlock.useItemOn et useWithoutItem, SignBlockEntity.updateSignText) :
//! - le kanban se dresse sur un bloc massif, face a qui le pose (seize sens), ou se plaque a un mur massif ;
//! - l'ema pend sous un appui en son milieu : sous un bloc plein, droit (quatre sens), ses deux chaines
//!   paralleles ; sous une palissade, une chaine, ou accroupi, en biais (seize sens), ses chaines jointes au
//!   milieu ; contre le cote d'un bloc, il prend une potence plantee dans ce cote et lui tourne le flanc ;
//! - celui qui pose un panneau en ecrit aussitot le devant ; un clic droit rouvre la face que l'on regarde, tant
//!   que personne d'autre ne l'ecrit et qu'il n'est pas cire ;
//! - une teinture colore la face regardee si elle porte un message, l'encre de hotaru-ika la fait luire, la
//!   poche d'encre sumi l'eteint, le rayon de mitsuro cire le panneau pour toujours.
//!
//! L'ecrit et ses regles sont dans `shared::kanban`.
use super::*;
use shared::kanban::{self, Sign};
use shared::woods;

impl Server {
    /// Ou se pose un panneau tenu, et dans quel sens : on suit les directions du regard, de la plus proche a la
    /// plus lointaine, celle du bloc clique d'abord. Le kanban : vers le bas, debout sur un bloc massif, face au
    /// joueur ; de cote, plaque au premier mur massif que le regard rencontre. L'ema : vers le haut, pendu a son
    /// appui ; de cote, a une potence, s'il a un bloc ou une autre potence sur un flanc. Rend le bloc et sa
    /// metadonnee, ou rien s'il ne tient nulle part.
    pub(crate) fn sign_state(&self, cell: [i32; 3], face: Option<[i32; 3]>, look: [f64; 3], yaw: f64, sneaking: bool, item: blocks::B) -> Option<(blocks::B, u8)> {
        use shared::signal::{add, neg, DIRS4};
        let (form, essence) = woods::of(item)?;
        let mut dirs = shared::nobori::nearest_directions(look);
        if let Some(i) = face.and_then(|n| dirs.iter().position(|d| *d == neg(n))) {
            dirs[..=i].rotate_right(1);
        }
        let at = |d: [i32; 3]| self.world.get(add(cell, d)).unwrap_or((AIR, 0));
        // Une face pleine : celle d'un cube qui arrete les corps (le feuillage ne porte rien).
        let full = |b: blocks::B, m: u8| blocks::shape(b) == blocks::Shape::Cube && blocks::solid(b, m) && !blocks::foliage(b);
        let index = |d: [i32; 3]| DIRS4.iter().position(|f| *f == d).map(|f| f as u8);
        if form == woods::SIGN {
            let massive = |d: [i32; 3]| {
                let (b, m) = at(d);
                blocks::massive(b, m)
            };
            let wall = dirs.iter().find(|d| d[1] == 0 && massive(**d)).and_then(|d| index(neg(*d))).map(|f| (woods::wall_sign(essence), f));
            for d in dirs {
                match d {
                    [0, 1, 0] => {}
                    [0, -1, 0] if massive(d) => return Some((woods::sign(essence), shared::nobori::rotation(yaw))),
                    [0, -1, 0] => {}
                    _ if wall.is_some() => return wall,
                    _ => {}
                }
            }
            return None;
        }
        // L'ema a sa potence (WallHangingSignBlock.getStateForPlacement, canPlace) : il regarde a l'oppose d'une
        // direction du regard qui ne suit pas la face cliquee, et il lui faut, sur un flanc, la face pleine d'un
        // bloc ou une autre potence dans le meme axe.
        let clicked = face.unwrap_or([0, 1, 0]);
        let holds = |facing: [i32; 3]| {
            [[facing[2], 0, -facing[0]], [-facing[2], 0, facing[0]]].into_iter().any(|side| {
                let (b, m) = at(side);
                if woods::form(b) == Some(woods::WALL_EMA) {
                    (DIRS4[(m & 3) as usize][0] != 0) == (facing[0] != 0)
                } else {
                    full(b, m)
                }
            })
        };
        let bracket = dirs
            .iter()
            .filter(|d| d[1] == 0 && !((d[0] != 0 && clicked[0] != 0) || (d[2] != 0 && clicked[2] != 0)))
            .map(|d| neg(*d))
            .find(|f| holds(*f))
            .and_then(index)
            .map(|f| (woods::wall_ema(essence), f));
        // L'ema pendu (CeilingHangingSignBlock.getStateForPlacement) : droit sous une face pleine, en biais et
        // chaines jointes sous un appui etroit ou accroupi ; sous un autre ema du meme axe, il le prolonge, droit.
        let (above, above_meta) = at([0, 1, 0]);
        let hangs = items::support_ok(woods::ema(essence), above);
        let toward = shared::signal::DIRS4[shared::signal::index4([yaw.sin(), 0.0, yaw.cos()]) as usize];
        let ahead_axis = (toward[0] != 0) as u8;
        let mut middle = !full(above, above_meta) || sneaking;
        if woods::is_ema(above) && !sneaking && kanban::axis(above, above_meta) == Some(ahead_axis) {
            middle = false;
        }
        let rotation = shared::nobori::rotation(yaw);
        let ceiling = (woods::ema(essence), if middle { rotation | woods::EMA_MIDDLE } else { kanban::square(rotation) });
        for d in dirs {
            match d {
                [0, -1, 0] => {}
                [0, 1, 0] if hangs => return Some(ceiling),
                [0, 1, 0] => {}
                _ if bracket.is_some() => return bracket,
                _ => {}
            }
        }
        None
    }

    /// Un autre joueur est-il en train d'ecrire ce panneau, a portee de lui (SignBlock.otherPlayerIsEditingSign,
    /// SignBlockEntity.playerIsTooFarAwayToEdit) ?
    fn sign_busy(&self, id: u32, pos: [i32; 3]) -> bool {
        let center = Vec3::new(pos[0] as f64 + 0.5, pos[1] as f64 + 0.5, pos[2] as f64 + 0.5);
        self.clients.iter().any(|(other, c)| *other != id && c.editing == Some(pos) && !c.dead && c.dim == self.dim && c.eye().distance(center) <= kanban::REACH)
    }

    /// Ouvre a un joueur la face d'un panneau : lui seul pourra en changer le texte. L'invitation part au prochain
    /// envoi, apres le bloc et son ecrit (voir `flush`).
    pub(crate) fn open_sign(&mut self, id: u32, pos: [i32; 3], back: bool) {
        let Some(c) = self.clients.get_mut(&id) else { return };
        c.editing = Some(pos);
        self.sign_due.retain(|d| d.0 != id);
        self.sign_due.push((id, pos, back));
    }

    /// Le clic droit sur un panneau. Vrai si le clic a servi.
    pub(crate) fn sign_use(&mut self, id: u32, pos: [i32; 3], b: blocks::B, bm: u8) -> bool {
        let Some(c) = self.clients.get(&id) else { return false };
        let (builds, creative, held) = (shared::rules::builds(c.mode), c.mode == shared::rules::CREATIVE, c.inv[c.sel]);
        let back = !kanban::faces_front(b, bm, pos, c.eye().to_array());
        let mut sign = Sign::decode(self.world.text(pos).unwrap_or(""));
        let busy = self.sign_busy(id, pos);
        if builds && !sign.waxed && !busy {
            let side = &mut sign.sides[back as usize];
            // Les encres ne prennent que sur une face qui porte un message ; la cire, toujours.
            let applied = match held.map(|st| st.id) {
                Some(dye) if shared::dyes::dye_color(dye).is_some() && side.written() => {
                    let color = shared::dyes::dye_color(dye).unwrap_or(side.color);
                    (color != side.color).then(|| side.color = color).map(|_| 0)
                }
                Some(items::GLOW_INK) if side.written() && !side.glow => {
                    side.glow = true;
                    Some(1)
                }
                Some(items::INK_SAC) if side.written() && side.glow => {
                    side.glow = false;
                    Some(2)
                }
                Some(items::MITSURO) => {
                    sign.waxed = true;
                    Some(3)
                }
                _ => None,
            };
            if let Some(what) = applied {
                self.world.set_text(pos, &sign.encode());
                self.sound(pos, shared::proto::sound::SIGN, what);
                if what == 1 {
                    self.emaki_event(id, shared::emaki::ev::GLOW_SIGN);
                }
                if let Some(c) = self.clients.get_mut(&id).filter(|_| !creative) {
                    c.inv[c.sel] = held.and_then(|st| (st.n > 1).then_some(Stack { n: st.n - 1, ..st }));
                    c.inv_dirty = true;
                }
                return true;
            }
        }
        if sign.waxed {
            self.sound(pos, shared::proto::sound::SIGN, 4);
            return true;
        }
        if busy || !builds {
            return false;
        }
        self.open_sign(id, pos, back);
        true
    }

    /// Le joueur a fini d'ecrire une face : ses lignes sont gardees s'il est bien celui a qui le panneau a ete
    /// ouvert, s'il en est encore assez pres, et si le panneau n'a pas ete cire entre-temps.
    pub(crate) fn sign_write(&mut self, id: u32, pos: [i32; 3], back: bool, lines: [String; 4]) {
        let Some(c) = self.clients.get_mut(&id) else { return };
        if c.editing.take() != Some(pos) || c.dead {
            return;
        }
        let center = Vec3::new(pos[0] as f64 + 0.5, pos[1] as f64 + 0.5, pos[2] as f64 + 0.5);
        if c.eye().distance(center) > kanban::REACH || !self.world.get(pos).is_some_and(|(b, _)| woods::is_sign(b)) {
            return;
        }
        let mut sign = Sign::decode(self.world.text(pos).unwrap_or(""));
        if sign.waxed {
            return;
        }
        sign.sides[back as usize].lines = lines.map(|l| kanban::clean(&l));
        self.world.set_text(pos, &sign.encode());
    }

    /// Aide au developpement (EPICUBE_DEMO=panneaux) : le kanban de chaque essence debout au premier rang, un mur
    /// qui porte les kanban plaques, une poutre d'ou pendent les ema, et deux ema a leur potence.
    pub(crate) fn demo_signs(&mut self) {
        use shared::blocks::{GRASS, STONE};
        use shared::dyes;
        let o = [self.spawn[0].floor() as i32 - 5, self.spawn[1].floor() as i32 - 2, self.spawn[2].floor() as i32 + 3];
        for z in -8..=12 {
            for x in -6..=16 {
                let p = [o[0] + x, o[1] - 1, o[2] + z];
                self.world.ensure((p[0] >> 4, p[2] >> 4));
                self.world.set(p, GRASS, 0);
                for dy in 0..9 {
                    self.world.set([p[0], o[1] + dy, p[2]], AIR, 0);
                }
            }
        }
        let write = |srv: &mut Server, p: [i32; 3], front: [&str; 4], color: u8, glow: bool, waxed: bool| {
            let mut sign = Sign { waxed, ..Default::default() };
            sign.sides[0] = kanban::Side { lines: front.map(String::from), color, glow };
            sign.sides[1].lines[1] = "Epicube".to_string();
            srv.world.set_text(p, &sign.encode());
        };
        let colors = [dyes::BLACK, dyes::RED, dyes::BLUE, dyes::GREEN, dyes::WHITE, dyes::YELLOW, dyes::PURPLE, dyes::PINK, dyes::ORANGE, dyes::CYAN];
        for e in 0..woods::COUNT {
            let x = o[0] + e as i32;
            let name = woods::NAMES[e as usize];
            // Debout, face au joueur (le sens 8), un sur trois en biais.
            let p = [x, o[1], o[2] + 2];
            self.world.set(p, woods::sign(e), [8, 7, 9][e as usize % 3]);
            write(self, p, ["Kanban", name, "", "~ Epicube ~"], colors[e as usize], e % 4 == 3, false);
            // Plaque a un mur de pierre, tourne vers le joueur (-z, le sens 3).
            self.world.set([x, o[1] + 1, o[2] + 7], STONE, 0);
            self.world.set([x, o[1], o[2] + 7], STONE, 0);
            let p = [x, o[1] + 1, o[2] + 6];
            self.world.set(p, woods::wall_sign(e), 3);
            write(self, p, ["Maison de thé", "", name, "→"], colors[(e as usize + 3) % 10], false, e == 0);
            // Pendu a une poutre, droit (le sens 8) ; un sur deux en biais, chaines jointes.
            self.world.set([x, o[1] + 3, o[2] + 4], woods::planks(e), 0);
            let p = [x, o[1] + 2, o[2] + 4];
            self.world.set(p, woods::ema(e), if e % 2 == 0 { 8 } else { 7 | woods::EMA_MIDDLE });
            write(self, p, ["Ema", name, "", ""], colors[(e as usize + 5) % 10], e % 5 == 1, false);
        }
        // Deux ema a leur potence, plantee dans un pilier ; ils regardent le joueur (-z).
        for (dx, e) in [(11, woods::SAKURA), (13, woods::SUGI)] {
            for dy in 0..3 {
                self.world.set([o[0] + dx + 1, o[1] + dy, o[2] + 2], woods::log(e), 0);
            }
            let p = [o[0] + dx, o[1] + 2, o[2] + 2];
            self.world.set(p, woods::wall_ema(e), 3);
            write(self, p, ["Sentō", "bains", "chauds", ""], dyes::BLACK, false, false);
        }
        self.world.updates.clear();
        self.spawn = [o[0] as f64 + 5.0, o[1] as f64, o[2] as f64 - 2.5];
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::blocks::STONE;
    use shared::dyes;
    use std::f64::consts::PI;
    use std::sync::mpsc;

    fn lab() -> (Server, [i32; 3]) {
        let mut srv = Server::new(7, None);
        srv.world.ensure((0, 0));
        let c = [8, 300, 8];
        for dz in -6..=6 {
            for dx in -6..=6 {
                srv.world.set([c[0] + dx, c[1], c[2] + dz], STONE, 0);
                for dy in 1..=6 {
                    srv.world.set([c[0] + dx, c[1] + dy, c[2] + dz], AIR, 0);
                }
            }
        }
        srv.world.updates.clear();
        (srv, c)
    }

    fn player(srv: &mut Server, id: u32, at: [f64; 3]) -> mpsc::Receiver<ServerMsg> {
        let (tx, rx) = mpsc::channel();
        let mut cl = Client::new(tx, at);
        cl.ready = true;
        cl.on_ground = true;
        cl.sent.insert((0, 0));
        srv.clients.insert(id, cl);
        rx
    }

    fn hold(srv: &mut Server, id: u32, st: Option<Stack>) {
        let cl = srv.clients.get_mut(&id).unwrap();
        cl.sel = 0;
        cl.inv[0] = st;
    }

    fn look(srv: &mut Server, yaw: f64, pitch: f64) {
        let cl = srv.clients.get_mut(&1).unwrap();
        (cl.yaw, cl.pitch) = (yaw, pitch);
    }

    fn lines(l: [&str; 4]) -> [String; 4] {
        l.map(String::from)
    }

    fn read(srv: &Server, p: [i32; 3]) -> Sign {
        Sign::decode(srv.world.text(p).unwrap_or(""))
    }

    /// Le kanban se dresse face au joueur ou se plaque a un mur ; l'ema pend droit sous un bloc plein, en biais
    /// sous une palissade ou accroupi, ou prend une potence contre le cote d'un bloc. Sans appui, ils tombent,
    /// sauf l'ema a sa potence.
    #[test]
    fn signs_stand_hang_and_fall() {
        let (mut srv, c) = lab();
        let _rx = player(&mut srv, 1, [c[0] as f64 + 0.5, c[1] as f64 + 1.0, c[2] as f64 - 2.5]);
        let e = woods::SUGI;
        let (sign, wall, ema, bracket) = (woods::sign(e), woods::wall_sign(e), woods::ema(e), woods::wall_ema(e));
        let up = [c[0], c[1] + 1, c[2]];
        // Sur le sol, en regardant vers +z : debout, tourne vers le joueur (le sens 8, vers -z), vierge.
        look(&mut srv, 0.0, -0.3);
        hold(&mut srv, 1, Some(Stack::new(sign, 16)));
        assert!(srv.place(1, c, up));
        assert_eq!(srv.world.get(up), Some((sign, 8)));
        assert_eq!((read(&srv, up), srv.clients[&1].inv[0].map(|s| s.n), srv.clients[&1].editing), (Sign::default(), Some(15), Some(up)));
        // Un huitieme de tour vers +x : deux sens de plus.
        srv.world.set(up, AIR, 0);
        assert_eq!(srv.world.text(up), None, "l'ecrit part avec le bloc");
        look(&mut srv, PI / 4.0, -0.3);
        assert!(srv.place(1, c, up));
        assert_eq!(srv.world.get(up), Some((sign, 10)));
        // Casse, il rend un kanban ; le sol retire, il tombe.
        srv.break_block(up, true);
        assert_eq!(srv.drops.iter().map(|d| (d.stack.id, d.stack.n)).collect::<Vec<_>>(), vec![(sign, 1)]);
        srv.drops.clear();
        // Contre un mur a +z : plaque, dos au mur (il regarde -z, le sens 3) ; le mur parti, il tombe en kanban.
        let (w1, w2) = ([c[0], c[1] + 2, c[2] + 3], [c[0], c[1] + 2, c[2] + 2]);
        srv.world.set(w1, STONE, 0);
        look(&mut srv, 0.0, 0.0);
        assert!(srv.place(1, w1, w2));
        assert_eq!(srv.world.get(w2), Some((wall, 3)));
        assert_eq!(items::support_dir(wall, 3), [0, 0, 1]);
        srv.world.set(w1, AIR, 0);
        srv.run_updates(2);
        assert_eq!(srv.world.get(w2), Some((AIR, 0)));
        assert_eq!(srv.drops.iter().map(|d| d.stack.id).collect::<Vec<_>>(), vec![sign]);
        srv.drops.clear();
        // Ni sol ni mur : le kanban ne se pose pas.
        let (roof, under) = ([c[0], c[1] + 4, c[2]], [c[0], c[1] + 3, c[2]]);
        srv.world.set(roof, STONE, 0);
        look(&mut srv, 0.0, 0.6);
        assert!(!srv.place(1, roof, under));
        // L'ema, lui, pend sous le bloc plein : droit (le sens 8), ses chaines paralleles.
        hold(&mut srv, 1, Some(Stack::new(ema, 16)));
        look(&mut srv, 0.3, 0.6);
        assert!(srv.place(1, roof, under));
        assert_eq!(srv.world.get(under), Some((ema, 8)));
        assert_eq!((items::support_dir(ema, 8), srv.clients[&1].editing), ([0, 1, 0], Some(under)));
        // Un second sous le premier, dans le meme axe : il le prolonge, droit. De travers : chaines jointes.
        let lower = [under[0], under[1] - 1, under[2]];
        assert!(srv.place(1, under, lower));
        assert_eq!(srv.world.get(lower), Some((ema, 8)));
        srv.world.set(lower, AIR, 0);
        look(&mut srv, PI / 2.0, 0.6);
        assert!(srv.place(1, under, lower));
        assert_eq!(srv.world.get(lower), Some((ema, 12 | woods::EMA_MIDDLE)), "de travers sous un ema");
        // Le bloc du dessus retire : les deux tombent, l'un apres l'autre.
        srv.world.set(roof, AIR, 0);
        srv.run_updates(4);
        assert_eq!((srv.world.get(under), srv.world.get(lower)), (Some((AIR, 0)), Some((AIR, 0))));
        assert_eq!(srv.drops.iter().map(|d| d.stack.id).collect::<Vec<_>>(), vec![ema, ema]);
        srv.drops.clear();
        // Accroupi sous un bloc plein, ou sous une palissade : en biais, chaines jointes au milieu.
        srv.world.set(roof, STONE, 0);
        look(&mut srv, PI / 8.0, 0.6);
        srv.clients.get_mut(&1).unwrap().sneaking = true;
        assert!(srv.place(1, roof, under));
        assert_eq!(srv.world.get(under), Some((ema, 9 | woods::EMA_MIDDLE)));
        srv.clients.get_mut(&1).unwrap().sneaking = false;
        srv.world.set(under, AIR, 0);
        srv.world.set(roof, woods::fence(e), 0);
        assert!(srv.place(1, roof, under));
        assert_eq!(srv.world.get(under), Some((ema, 9 | woods::EMA_MIDDLE)));
        srv.world.set(under, AIR, 0);
        srv.world.set(roof, AIR, 0);
        // Contre le cote +x d'un pilier, en regardant vers +z : une potence plantee dans le pilier, l'ema face au
        // joueur (-z, le sens 3). Sans bloc sur un flanc, pas de potence.
        let (pillar, side) = ([c[0] - 1, c[1] + 2, c[2]], [c[0], c[1] + 2, c[2]]);
        srv.world.set(pillar, STONE, 0);
        look(&mut srv, 0.2, 0.0);
        assert!(srv.place(1, pillar, side));
        assert_eq!(srv.world.get(side), Some((bracket, 3)));
        assert!(!items::needs_support(bracket) && items::needs_support(ema) && items::needs_support(wall));
        // Une autre potence a sa suite, dans le meme axe, tient a la premiere.
        let next = [c[0] + 1, c[1] + 2, c[2]];
        assert!(srv.place(1, side, next));
        assert_eq!(srv.world.get(next), Some((bracket, 3)));
        // Le pilier s'en va : les ema a potence restent (WallHangingSignBlock), et rendent un ema une fois casses.
        srv.world.set(pillar, AIR, 0);
        srv.run_updates(3);
        assert_eq!((srv.world.get(side), srv.world.get(next)), (Some((bracket, 3)), Some((bracket, 3))));
        srv.break_block(side, true);
        assert_eq!(srv.drops.iter().map(|d| d.stack.id).collect::<Vec<_>>(), vec![ema]);
        // Seule la potence arrete les corps : deux seiziemes en haut de la case.
        assert!(blocks::solid(bracket, 3) && !blocks::solid(ema, 8) && !blocks::solid(sign, 8) && !blocks::solid(wall, 3));
        assert_eq!(blocks::boxes(bracket, 3, true, |_, _| AIR), vec![[0.0, 0.875, 0.375, 1.0, 1.0, 0.625]]);
        assert_eq!(blocks::boxes(bracket, 0, true, |_, _| AIR), vec![[0.375, 0.875, 0.0, 0.625, 1.0, 1.0]]);
    }

    /// Celui qui pose un panneau l'ecrit ; les autres attendent qu'il ait fini ; un clic droit rouvre la face que
    /// l'on regarde ; la teinture, l'encre et la cire font leur office.
    #[test]
    fn signs_are_written_dyed_lit_and_waxed() {
        let (mut srv, c) = lab();
        let rx = player(&mut srv, 1, [c[0] as f64 + 0.5, c[1] as f64 + 1.0, c[2] as f64 - 2.5]);
        let rx2 = player(&mut srv, 2, [c[0] as f64 + 0.5, c[1] as f64 + 1.0, c[2] as f64 + 2.5]);
        let sign = woods::sign(woods::HINOKI);
        let up = [c[0], c[1] + 1, c[2]];
        look(&mut srv, 0.0, -0.3);
        hold(&mut srv, 1, Some(Stack::new(sign, 1)));
        assert!(srv.place(1, c, up));
        // L'invitation a ecrire suit le bloc et son ecrit vierge.
        srv.flush();
        let got: Vec<u8> = rx
            .try_iter()
            .filter_map(|m| match m {
                ServerMsg::BlockChange { pos, b, .. } if pos == up && b == sign => Some(0),
                ServerMsg::Text { pos, .. } if pos == up => Some(1),
                ServerMsg::EditSign { pos, back: false } if pos == up => Some(2),
                _ => None,
            })
            .collect();
        assert_eq!(got, vec![0, 1, 2], "le devant s'ouvre a qui le pose");
        // Le second joueur ne peut ni l'ouvrir ni l'ecrire pendant ce temps.
        assert!(!srv.sign_use(2, up, sign, 8));
        srv.sign_write(2, up, false, lines(["pirate", "", "", ""]));
        assert_eq!(read(&srv, up), Sign::default());
        // Le premier ecrit : les lignes sont nettoyees et annoncees ; il n'ecrit qu'une fois.
        srv.sign_write(1, up, false, lines(["Bienvenue\u{7}", "au village", "", &"x".repeat(100)]));
        let s = read(&srv, up);
        assert_eq!((s.sides[0].lines[0].as_str(), s.sides[0].lines[1].as_str(), s.sides[0].lines[3].len()), ("Bienvenue", "au village", kanban::MAX_CHARS));
        assert_eq!(srv.clients[&1].editing, None);
        srv.sign_write(1, up, false, lines(["encore", "", "", ""]));
        assert_eq!(read(&srv, up).sides[0].lines[0], "Bienvenue");
        srv.flush();
        assert!(rx2.try_iter().any(|m| matches!(m, ServerMsg::Text { pos, text } if pos == up && text.contains("\nBienvenue\nau village\n"))));
        // Le second, derriere le kanban (il regarde -z, le joueur 2 est a +z), ouvre le derriere et l'ecrit.
        assert!(srv.sign_use(2, up, sign, 8));
        srv.flush();
        assert!(rx2.try_iter().any(|m| matches!(m, ServerMsg::EditSign { pos, back: true } if pos == up)));
        srv.sign_write(2, up, true, lines(["", "sortie", "", ""]));
        assert_eq!((read(&srv, up).sides[1].lines[1].as_str(), read(&srv, up).sides[0].lines[0].as_str()), ("sortie", "Bienvenue"));
        // Trop loin de son panneau, on n'ecrit plus.
        assert!(srv.sign_use(1, up, sign, 8));
        srv.clients.get_mut(&1).unwrap().pos[2] -= 9.0;
        srv.sign_write(1, up, false, lines(["de loin", "", "", ""]));
        assert_eq!(read(&srv, up).sides[0].lines[0], "Bienvenue");
        srv.clients.get_mut(&1).unwrap().pos[2] += 9.0;
        // La teinture rouge colore le devant (une teinture de moins) ; la meme, une seconde fois, ne prend pas et
        // ouvre l'ecriture.
        hold(&mut srv, 1, Some(Stack::new(dyes::dye(dyes::RED), 2)));
        assert!(srv.sign_use(1, up, sign, 8));
        assert_eq!((read(&srv, up).sides[0].color, read(&srv, up).sides[1].color, srv.clients[&1].inv[0].map(|s| s.n)), (dyes::RED, dyes::BLACK, Some(1)));
        assert_eq!(srv.clients[&1].editing, None);
        assert!(srv.sign_use(1, up, sign, 8));
        assert_eq!((srv.clients[&1].inv[0].map(|s| s.n), srv.clients[&1].editing), (Some(1), Some(up)));
        srv.sign_write(1, up, false, lines(["Bienvenue", "", "", ""]));
        // L'encre de hotaru-ika fait luire, la poche d'encre sumi eteint ; chacune une fois.
        hold(&mut srv, 1, Some(Stack::new(items::INK_SAC, 1)));
        assert!(srv.sign_use(1, up, sign, 8));
        assert_eq!((read(&srv, up).sides[0].glow, srv.clients[&1].inv[0].map(|s| s.n), srv.clients[&1].editing), (false, Some(1), Some(up)), "rien a eteindre : on ecrit");
        srv.sign_write(1, up, false, lines(["Bienvenue", "", "", ""]));
        hold(&mut srv, 1, Some(Stack::new(items::GLOW_INK, 1)));
        assert!(srv.sign_use(1, up, sign, 8));
        assert_eq!((read(&srv, up).sides[0].glow, read(&srv, up).sides[1].glow, srv.clients[&1].inv[0]), (true, false, None));
        hold(&mut srv, 1, Some(Stack::new(items::INK_SAC, 1)));
        assert!(srv.sign_use(1, up, sign, 8));
        assert_eq!((read(&srv, up).sides[0].glow, srv.clients[&1].inv[0]), (false, None));
        // Une face sans message ne prend pas la teinture.
        let blank = [c[0] + 2, c[1] + 1, c[2]];
        srv.world.set(blank, sign, 8);
        hold(&mut srv, 1, Some(Stack::new(dyes::dye(dyes::BLUE), 1)));
        assert!(srv.sign_use(1, blank, sign, 8));
        assert_eq!((read(&srv, blank).sides[0].color, srv.clients[&1].inv[0].map(|s| s.n), srv.clients[&1].editing), (dyes::BLACK, Some(1), Some(blank)));
        srv.sign_write(1, blank, false, lines(["", "", "", ""]));
        // Le rayon de mitsuro cire le panneau : plus de teinture, plus d'ecriture, pour personne.
        hold(&mut srv, 1, Some(Stack::new(items::MITSURO, 1)));
        assert!(srv.sign_use(1, up, sign, 8));
        assert!(read(&srv, up).waxed && srv.clients[&1].inv[0].is_none());
        hold(&mut srv, 1, Some(Stack::new(dyes::dye(dyes::BLUE), 1)));
        assert!(srv.sign_use(1, up, sign, 8));
        assert_eq!((read(&srv, up).sides[0].color, srv.clients[&1].inv[0].map(|s| s.n), srv.clients[&1].editing), (dyes::RED, Some(1), None));
        assert!(srv.sign_use(2, up, sign, 8));
        assert_eq!(srv.clients[&2].editing, None);
        // En creatif, rien ne se consomme. En mode aventure, on ne touche a rien.
        let other = [c[0] - 2, c[1] + 1, c[2]];
        srv.world.set(other, sign, 8);
        srv.world.set_text(other, &Sign { sides: [kanban::Side { lines: lines(["a", "", "", ""]), ..Default::default() }, Default::default()], waxed: false }.encode());
        srv.clients.get_mut(&1).unwrap().mode = shared::rules::CREATIVE;
        assert!(srv.sign_use(1, other, sign, 8));
        assert_eq!((read(&srv, other).sides[0].color, srv.clients[&1].inv[0].map(|s| s.n)), (dyes::BLUE, Some(1)));
        srv.clients.get_mut(&1).unwrap().mode = shared::rules::ADVENTURE;
        hold(&mut srv, 1, Some(Stack::new(dyes::dye(dyes::GREEN), 1)));
        assert!(!srv.sign_use(1, other, sign, 8));
        assert_eq!(read(&srv, other).sides[0].color, dyes::BLUE);
        // L'ecrit voyage avec le chunk : un nouveau venu le recoit, une sauvegarde le garde.
        let data = srv.world.chunks[&(0, 0)].c.encode();
        let back = shared::chunk::Chunk::decode(&data).expect("relu");
        assert_eq!(back.text_at(up[0] as usize, up[1] as usize, up[2] as usize).map(Sign::decode), Some(read(&srv, up)));
        // Les sons : teinture, lueur, encre, cire, puis le refus du panneau cire.
        let heard: Vec<u8> = rx.try_iter().chain(rx2.try_iter()).filter_map(|m| match m { ServerMsg::Sound { kind, pitch, .. } if kind == shared::proto::sound::SIGN => Some(pitch), _ => None }).collect();
        for what in 0..=4 {
            assert!(heard.contains(&what), "son {what} : {heard:?}");
        }
    }
}
