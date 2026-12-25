//! Les plats que l'on partage (lot M11), le poele qui chauffe la piece (M3) et les habits de montagne (M12) ; ce qui ne
//! change pas est dans `shared::suisse::{cuisine, meubles, habits}`.
//!
//! La fondue : du fromage et du jus de raisin au caquelon, puis chacun trempe son pain. On clique pour le plonger, on
//! clique pour le remonter, ni trop tot ni trop tard. Un pain perdu vaut un gage. Plus on est autour, plus elle rechauffe.
//! La raclette : une demi-meule posee pres d'un feu ; elle fond, on racle, on recommence.
use super::*;
use crate::passeurs::chauffe;
use glam::DVec3 as Vec3;
use shared::apport as ap;
use shared::suisse::{cuisine, habits, meubles};
use shared::usa::dits::dit;

/// Un plat en cours : ou, qui y a mange et quand, qui a son pain dedans et depuis quand.
pub(crate) struct Plat {
    dim: Terre,
    pos: [i32; 3],
    pub convives: HashMap<u32, u64>,
    pub dedans: HashMap<u32, u64>,
    /// La raclette : quand la croute sera fondue.
    pret: u64,
}

/// Un convive est encore de la table une minute apres sa derniere bouchee.
const MINUTE: u64 = 1200;
/// Le temps que la meule fonde (ticks).
const FOND: u64 = 160;
/// Les gages de qui perd son pain.
const GAGES: [&str; 6] = [
    "{} a perdu son pain : il faut chanter un couplet.",
    "{} a perdu son pain : c'est sa tournée de jus de raisin.",
    "{} a perdu son pain : un tour de la table à cloche-pied.",
    "{} a perdu son pain : il faut raconter sa pire chute.",
    "{} a perdu son pain : corvée de vaisselle.",
    "{} a perdu son pain : tout le monde l'a vu. Tout le monde.",
];

impl Server {
    fn plat(&mut self, pos: [i32; 3]) -> &mut Plat {
        let (dim, tick) = (self.dim, self.tick);
        let k = self.alpes.plats.iter().position(|p| p.dim == dim && p.pos == pos).unwrap_or_else(|| {
            self.alpes.plats.push(Plat { dim, pos, convives: HashMap::new(), dedans: HashMap::new(), pret: tick + FOND });
            self.alpes.plats.len() - 1
        });
        &mut self.alpes.plats[k]
    }

    fn autour(&self, pos: [i32; 3], texte: &str) {
        let c = Vec3::new(pos[0] as f64 + 0.5, pos[1] as f64, pos[2] as f64 + 0.5);
        for (id, p) in self.presents() {
            if p.distance(c) < 16.0 {
                self.tell(id, texte, shared::proto::chat::INFO);
            }
        }
    }

    /// Mange une bouchee : la faim, la reserve, et la chaleur que l'on garde.
    fn bouchee(&mut self, id: u32, faim: f64, reserve: f64, chaud: u32) {
        let fin = self.tick + chaud as u64;
        if let Some(c) = self.clients.get_mut(&id) {
            c.hunger = (c.hunger + faim).min(20.0);
            c.saturation = (c.saturation + reserve).min(c.hunger);
            c.chaud = c.chaud.max(fin);
            c.stats_dirty = true;
        }
    }

    /// Prend un objet tenu qui plait a `ok`.
    fn prendre_tenu(&mut self, id: u32, ok: impl Fn(items::Id) -> bool) -> Option<Stack> {
        let c = self.clients.get_mut(&id)?;
        let st = c.inv[c.sel].filter(|s| ok(s.id))?;
        if c.mode != shared::rules::CREATIVE {
            c.inv[c.sel] = (st.n > 1).then_some(Stack { n: st.n - 1, ..st });
            c.inv_dirty = true;
        }
        Some(st)
    }

    /// Le clic sur un caquelon : on le remplit, on y trempe son pain, on le remonte.
    pub(crate) fn tremper_son_pain(&mut self, id: u32, pos: [i32; 3]) -> bool {
        let Some((b, m)) = self.world.get(pos) else { return false };
        let (parts, tick) = (meubles::etat(b, m).unwrap_or(0), self.tick);
        let tenu = self.clients.get(&id).and_then(|c| c.held());
        if parts == 0 {
            // Vide : du fromage qui fond bien, et du jus de raisin dans le sac.
            if !tenu.is_some_and(cuisine::fond) {
                self.info(id, &dit("Il faut un fromage qui fond, jeune ou mi-vieux, et un jus de raisin.", &[]));
                return tenu.is_none();
            }
            let jus = self.clients.get_mut(&id).and_then(|c| c.inv.iter_mut().find(|s| s.is_some_and(|s| s.id == ap::JUS_RAISIN)));
            let Some(jus) = jus else {
                self.info(id, &dit("Il manque le jus de raisin.", &[]));
                return true;
            };
            *jus = jus.and_then(|s| (s.n > 1).then_some(Stack { n: s.n - 1, ..s }));
            self.prendre_tenu(id, cuisine::fond);
            if let Some(c) = self.clients.get_mut(&id) {
                c.inv_dirty = true;
            }
            self.world.set(pos, b, m & 3 | cuisine::PARTS << 2);
            self.sound(pos, shared::proto::sound::SPLASH, 0);
            self.autour(pos, &dit("La fondue est prête : du pain, une place, et ne le lâchez pas.", &[]));
            return true;
        }
        let nom = self.clients.get(&id).map_or(String::new(), |c| c.name.clone());
        let Some(depuis) = self.plat(pos).dedans.remove(&id) else {
            if self.prendre_tenu(id, cuisine::pain).is_none() {
                self.info(id, &dit("Il faut du pain à tremper.", &[]));
                return true;
            }
            self.plat(pos).dedans.insert(id, tick);
            self.info(id, &dit("Votre pain est dans la fondue… remontez-le au bon moment.", &[]));
            return true;
        };
        if !cuisine::FIL.contains(&(tick - depuis)) {
            if tick - depuis < *cuisine::FIL.start() {
                // Un clic de trop : le pain est encore dedans.
                self.plat(pos).dedans.insert(id, depuis);
                return true;
            }
            self.gage(pos, &nom);
            return true;
        }
        let p = self.plat(pos);
        p.convives.insert(id, tick);
        let n = p.convives.len();
        self.bouchee(id, 5.0, 6.0, cuisine::chaleur(n));
        self.world.set(pos, b, m & 3 | (parts - 1) << 2);
        self.act(id, shared::proto::act::SWING);
        self.info(id, &dit("Le fil est long, le pain est doré. À table : {} convive(s).", &[&n.to_string()]));
        if parts == 1 {
            self.autour(pos, &dit("{} gratte la croûte du fond : la meilleure part.", &[&nom]));
        }
        true
    }

    fn gage(&mut self, pos: [i32; 3], nom: &str) {
        let k = self.rng.range(0, GAGES.len() as i32) as usize;
        self.sound(pos, shared::proto::sound::SPLASH, 1);
        self.autour(pos, &dit(GAGES[k], &[nom]));
    }

    /// Le clic sur la demi-meule : si un feu la fait fondre, on racle une part.
    pub(crate) fn racler(&mut self, id: u32, pos: [i32; 3]) -> bool {
        let Some((b, m)) = self.world.get(pos).filter(|x| x.0 == ap::DEMI_MEULE) else { return false };
        let feu = (-1..=1).any(|y| (-3..=3).any(|z| (-3..=3).any(|x| self.world.get([pos[0] + x, pos[1] + y, pos[2] + z]).is_some_and(|(b, m)| matches!(b, blocks::IRORI | blocks::FIRE) || chauffe(b, m)))));
        if !feu {
            self.info(id, &dit("La meule ne fond pas : il lui faut un feu à trois blocs.", &[]));
            return true;
        }
        let tick = self.tick;
        let p = self.plat(pos);
        if tick < p.pret {
            self.info(id, &dit("Patience, elle fond…", &[]));
            return true;
        }
        p.pret = tick + FOND;
        p.convives.insert(id, tick);
        let racle = meubles::etat(b, m).unwrap_or(0) + 1;
        if racle > 7 {
            self.world.set(pos, AIR, 0);
        } else {
            self.world.set(pos, b, m & 3 | racle << 2);
        }
        self.give(id, Stack::new(ap::RACLETTE, 1));
        self.sound(pos, shared::proto::sound::STRIP, 0);
        true
    }

    pub(crate) fn tick_tables(&mut self) {
        let (dim, tick) = (self.dim, self.tick);
        // Le pain oublie dans la fondue est perdu.
        let mut perdus = Vec::new();
        for p in self.alpes.plats.iter_mut().filter(|p| p.dim == dim) {
            p.convives.retain(|_, t| tick < *t + MINUTE);
            p.dedans.retain(|id, t| {
                let garde = tick <= *t + *cuisine::FIL.end();
                if !garde {
                    perdus.push((p.pos, *id));
                }
                garde
            });
        }
        for (pos, id) in perdus {
            if let Some(nom) = self.clients.get(&id).map(|c| c.name.clone()) {
                self.gage(pos, &nom);
            }
        }
        self.alpes.plats.retain(|p| p.dim != dim || !p.convives.is_empty() || !p.dedans.is_empty() || tick < p.pret + MINUTE);
        if tick % 20 == 11 {
            self.se_chauffer();
        }
    }

    /// Le poele allume chauffe la piece : sous un toit, a sept blocs et sans mur entre deux, on n'a plus froid.
    fn se_chauffer(&mut self) {
        const R: i32 = meubles::CHAUFFE;
        for (id, p) in self.presents() {
            let c = [p.x.floor() as i32, p.y.floor() as i32, p.z.floor() as i32];
            if self.dehors(p.x, p.y + 1.0, p.z) {
                continue;
            }
            let poele = (-2..=2).flat_map(|y| (-R..=R).flat_map(move |z| (-R..=R).map(move |x| [x, y, z]))).filter(|d| d[0] * d[0] + d[2] * d[2] <= R * R).map(|d| [c[0] + d[0], c[1] + d[1], c[2] + d[2]]).find(|q| self.world.get(*q).is_some_and(|(b, m)| chauffe(b, m)) && self.meme_piece(p + Vec3::Y * 1.4, *q));
            if poele.is_some() {
                let fin = self.tick + 60;
                if let Some(k) = self.clients.get_mut(&id) {
                    k.chaud = k.chaud.max(fin);
                    k.fatigue_du_froid();
                }
            }
        }
    }

    /// Rien de plein entre les yeux et le poele.
    fn meme_piece(&self, a: Vec3, q: [i32; 3]) -> bool {
        let b = Vec3::new(q[0] as f64 + 0.5, q[1] as f64 + 0.8, q[2] as f64 + 0.5);
        let n = (a.distance(b) * 3.0).ceil().max(1.0) as i32;
        (1..n).all(|k| {
            let p = a + (b - a) * (k as f64 / n as f64);
            let c = [p.x.floor() as i32, p.y.floor() as i32, p.z.floor() as i32];
            c == q || self.world.get(c).is_some_and(|(x, m)| !blocks::solid(x, m) || !blocks::opaque(x))
        })
    }
}

impl Client {
    /// Au chaud : le gel s'en va deux fois plus vite.
    fn fatigue_du_froid(&mut self) {
        if self.frozen > 0 {
            self.frozen = self.frozen.saturating_sub(20);
            self.stats_dirty = true;
        }
    }

    /// Ce que les habits de montagne prennent a la fatigue : le loden sous la pluie, le bonnet en altitude.
    pub(crate) fn repos_des_alpes(&self, mouille: bool) -> f64 {
        habits::fatigue(&self.armor, mouille, self.pos[1] >= HAUT)
    }
}

/// L'alpage commence la : cent vingt-cinq blocs au-dessus des lacs.
const HAUT: f64 = 127.0 + shared::suisse::betes::ALPAGE as f64;
