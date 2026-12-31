//! Les compagnons, comme TamableAnimal, Wolf et Cat de Minecraft 26.3.
//!
//! L'okami (le loup) :
//! - sauvage, il chasse le tanuki (une chance sur dix par tick d'en choisir un a 16 blocs, sans avoir a le
//!   voir) ; sauvage ou non, il chasse le samourai squelette ; qui le frappe le met en colere 20 a 39 secondes,
//!   et il ameute les okami a 16 blocs (10 de haut) : sauvages comme lui, ou du meme maitre ;
//! - il bondit sur sa cible a 2 a 4 blocs (0,4 bloc par tick, une fois sur cinq) et mord de 4 toutes les
//!   secondes ;
//! - un os l'apprivoise une fois sur trois (jamais en colere) : il s'assied, passe a 40 PV, prend un collier
//!   rouge ; toute viande et tout poisson soignent un okami apprivoise blesse de deux fois leur valeur
//!   nourrissante ;
//! - apprivoise, il suit son maitre (des 10 blocs, jusqu'a 2), le rejoint d'un bond au-dela de 12, s'assied ou
//!   se releve d'un clic de son maitre (un coup le releve) ; il defend son maitre : il attaque qui le blesse et
//!   ce qu'il frappe, sauf la lanterne hantee, les compagnons apprivoises (les okami d'un autre maitre
//!   exceptes) et les joueurs quand le combat entre joueurs est coupe ;
//! - deux okami apprivoises, debout, nourris, donnent un petit apprivoise du meme maitre.
//!
//! Le neko (le chat) :
//! - sauvage, il fuit les joueurs a 16 blocs (0,8, puis 1,33 a moins de 7), sauf celui qui tient du poisson
//!   cru : il approche alors a pas comptes, et le moindre geste a moins de 6 blocs (un dixieme de bloc, 5 degres
//!   de regard) l'effarouche cinq secondes ; il s'en va au bout de deux minutes s'il n'est pas apprivoise ;
//! - le poisson cru l'apprivoise une fois sur trois ; il soigne un neko blesse de sa valeur nourrissante ;
//! - apprivoise, il suit son maitre (des 10 blocs, jusqu'a 5), s'assied sur ordre, va se coucher sur les futons
//!   et s'asseoir sur les coffres (qui ne s'ouvrent plus), les fours allumes et les futons, a 8 blocs, pour une
//!   a trois minutes ; quand son maitre dort a 10 blocs, il le rejoint sur son futon, et s'il y a passe la nuit,
//!   lui laisse au reveil un cadeau sept fois sur dix ;
//! - dans les villages, un neko errant nait toutes les minutes pres d'un joueur, tant que moins de cinq y rodent.
//!
//! Le samourai squelette fuit l'okami a 6 blocs, et la lanterne hantee le neko (voir `tick_mobs`).
use super::*;

/// Le collier d'un compagnon tout juste apprivoise : rouge (l'ordre des teintures de Minecraft).
pub(crate) const RED_COLLAR: u8 = 14;

/// La cle du compte d'un joueur, gardee par ses compagnons : son identifiant en hexadecimal.
pub(crate) fn owner_key(account: &shared::account::Id) -> String {
    account.iter().map(|b| format!("{b:02x}")).collect()
}

/// Un bloc ou le neko va se coucher (un futon) ou s'asseoir (coffre, four allume, futon), comme
/// CatLieOnBlockGoal et CatSitOnBlockGoal.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Perch {
    pub at: [i32; 3],
    pub lie: bool,
    /// Ticks d'essai (positifs, abandon au-dela de 1200) puis de sejour (negatifs, jusqu'a `stay`).
    t: i32,
    stay: i32,
    pub reached: bool,
}
crate::coutures::suit!(Perch: at);

/// Ce qui fait d'une creature un compagnon.
#[derive(Clone, Debug, Default)]
pub(crate) struct Pet {
    /// Le compte du maitre (voir `owner_key`) ; aucun : sauvage.
    pub owner: Option<String>,
    /// Assis sur ordre de son maitre.
    pub sitting: bool,
    /// La couleur du collier (l'ordre des teintures) et la robe.
    pub collar: u8,
    pub variant: u8,
    /// La creature qu'il chasse ou combat (sa cible joueur est `Mob::target`).
    pub prey: Option<u32>,
    /// Ticks de colere (okami) ; le joueur qui l'a fache.
    pub anger: i32,
    pub anger_at: Option<u32>,
    pub following: bool,
    /// Ticks avant de regarder s'il faut rejoindre le maitre d'un bond.
    pub recalc: i32,
    /// Neko : il rejoint son maitre endormi ; ticks passes contre lui (couche au-dela de 16).
    pub relax: bool,
    pub on_bed: i32,
    /// Neko sauvage : un joueur le tente avec du poisson ; ticks d'effarouchement ; ou se tenait ce joueur en
    /// entrant a 6 blocs, et son regard au tick d'avant.
    pub tempted: bool,
    pub calm: i32,
    pub bait: Option<(Vec3, f64, f64)>,
    /// Neko : ticks avant de chercher un futon ou se coucher, un bloc ou s'asseoir ; le bloc choisi.
    pub lie_cd: i32,
    pub sit_cd: i32,
    pub perch: Option<Perch>,
    /// Ticks de vie (un neko sauvage s'en va passe 2400) ; nourri, il reste.
    pub lived: u32,
    pub kept: bool,
    /// Ce qui a ete montre aux joueurs.
    pub shown: i16,
    /// L'armure d'okami qu'il porte (voir `yoroi_soak`).
    pub yoroi: Option<Stack>,
}
crate::coutures::suit!(Pet: perch, bait);

/// Qui s'en prend a un compagnon ou a son maitre.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Foe {
    Player(u32),
    Mob(u32),
}

/// Un maitre present dans ce monde.
pub(crate) struct Owner {
    pub id: u32,
    pub pos: Vec3,
    /// Le futon ou il dort.
    pub bed: Option<[i32; 3]>,
}

/// Une creature vue par les autres pendant le tick.
pub(crate) struct Body {
    pub id: u32,
    pub kind: shared::mobs::Espece,
    pub pos: Vec3,
    pub hw: f64,
    pub h: f64,
    /// Le futon du maitre ou ce neko se prelasse.
    pub on_bed: Option<[i32; 3]>,
    /// Elle a un maitre (la kamoshika ne crache que sur les okami sauvages).
    pub tame: bool,
    /// Un petit (l'ourson que le higuma defend).
    pub baby: bool,
    /// Hors de l'eau (le petit umigame qu'on chasse sur la plage, Turtle.BABY_ON_LAND_SELECTOR).
    pub land: bool,
}

/// L'etat du monde au debut du tick des creatures, pour les compagnons (les creatures sont alors sorties du
/// serveur une a une).
#[derive(Default)]
pub(crate) struct Scene {
    pub owners: HashMap<String, Owner>,
    pub keys: HashMap<u32, String>,
    /// Ou se tient chaque joueur, et son regard (lacet, tangage).
    pub poses: HashMap<u32, (Vec3, f64, f64)>,
    /// Ce qu'il tient dans chaque main.
    pub hands: HashMap<u32, (Option<shared::items::Id>, Option<shared::items::Id>)>,
    pub bodies: Vec<Body>,
    /// Les tanuki bleus, que l'onmyoji fait rouges (voir `onmyoji`).
    pub blue: Vec<(u32, Vec3)>,
}

impl Scene {
    pub(crate) fn body(&self, id: u32) -> Option<&Body> {
        self.bodies.iter().find(|b| b.id == id)
    }

    /// Le plus proche des `kind` a moins de `r` blocs : ce que fuient le samourai squelette (l'okami) et la
    /// lanterne hantee (le neko).
    pub(crate) fn nearest(&self, kind: shared::mobs::Espece, at: Vec3, r: f64) -> Option<Vec3> {
        self.bodies
            .iter()
            .filter(|b| b.kind == kind && b.pos.distance(at) < r)
            .min_by(|a, b| a.pos.distance(at).total_cmp(&b.pos.distance(at)))
            .map(|b| b.pos)
    }
}

impl Mob {
    /// Les PV maximum : 40 pour un okami apprivoise ; l'attribut de vie (G20) part de cette base.
    pub(crate) fn max_hp(&self) -> f64 {
        let base = self.species_hp();
        self.attrs.value(shared::zokusei::MAX_HEALTH, base)
    }

    /// G20 : son coup et son armure, ceux de son espece corriges par ses attributs.
    pub(crate) fn melee(&self) -> f64 {
        // G23 : le kubikiri-usagi frappe de 8 : les 3 de l'usagi, et 5 de plus (EVIL_ATTACK_POWER_MODIFIER).
        let base = if self.kind == mk::USAGI && self.pet.variant == mk::USAGI_KILLER { 3.0 + 5.0 } else { mk::melee(self.espece()) };
        self.attrs.value(shared::zokusei::ATTACK_DAMAGE, base)
    }

    pub(crate) fn armor_pts(&self) -> f64 {
        // G23 : le kubikiri-usagi a 8 d'armure.
        let base = if self.kind == mk::USAGI && self.pet.variant == mk::USAGI_KILLER { 8.0 } else { mk::armor(self.kind) };
        self.attrs.value(shared::zokusei::ARMOR, base)
    }

    pub(crate) fn species_hp(&self) -> f64 {
        if mk::nuppe_kind(self.kind) {
            // Le nuppeppo : le carre de sa taille.
            mk::nuppe::hp(self.size.max(1))
        } else if self.horde.hp > 0.0 {
            // Le chef des oni : 2 a 5 fois les PV d'un oni.
            self.horde.hp
        } else if self.kind == mk::OKAMI && self.pet.owner.is_some() {
            mk::OKAMI_TAME_HP
        } else if mk::equine(self.kind) && self.steed.stats[0] > 0.0 {
            self.steed.stats[0]
        } else if self.kind == mk::PANDA && super::panda::temper(self) == shared::panda::WEAK {
            10.0
        } else {
            mk::max_hp(self.espece())
        }
    }

    /// Un compagnon apprivoise.
    pub(crate) fn tame(&self) -> bool {
        mk::tamable(self.kind) && self.pet.owner.is_some()
    }

    /// Il peut s'accoupler : un animal, ou un compagnon apprivoise qui n'est pas assis.
    /// Un equide ne s'accouple qu'apprivoise, en pleine sante et sans cavalier (AbstractHorse.canParent) ; le
    /// raba jamais.
    /// Un panda paresseux couche sur le dos : il ne suit pas le bambou tenu.
    pub(crate) fn panda_lying(&self) -> bool {
        self.kind == mk::PANDA && self.panda.shown & shared::panda::LIE != 0
    }

    pub(crate) fn can_mate(&self) -> bool {
        if mk::equine(self.kind) {
            return self.kind != mk::RABA && super::montures::tamed(self) && self.ride.seats.is_empty() && self.hp >= self.max_hp();
        }
        // L'umigame qui porte deja ses oeufs ne s'accouple plus (Turtle.canFallInLove).
        if self.kind == mk::UMIGAME {
            return !self.umigame.egg;
        }
        !mk::tamable(self.kind) || (self.pet.owner.is_some() && !self.pet.sitting)
    }
}

/// L'etat visible d'un compagnon (voir `shared::mobs::pet`).
pub(crate) fn shown_state(m: &Mob) -> Option<i16> {
    if !mk::tamable(m.kind) || m.kind == mk::MEJIRO {
        return None;
    }
    let p = &m.pet;
    let perched = p.perch.filter(|q| q.reached);
    let state = mk::pet::pack(
        p.sitting || perched.is_some_and(|q| !q.lie) || (p.relax && p.on_bed > 0 && p.on_bed <= 16),
        p.owner.is_some(),
        p.anger > 0,
        perched.is_some_and(|q| q.lie) || p.on_bed > 16,
        p.collar,
        p.variant,
    );
    Some(mk::pet::with_armor(state, p.yoroi.map_or(0, |y| mk::pet::armor_look(y.dur))))
}

/// Ce que l'armure d'okami retient d'un coup (Wolf.actuallyHurt) : tout ; elle s'use d'autant (arrondi au-dessus),
/// et se brise a bout d'usure. Renvoie les degats qui passent, et ce qui arrive a l'armure (`YOROI_*`).
pub(crate) fn yoroi_soak(m: &mut Mob, d: f64) -> (f64, Option<u8>) {
    let Some(y) = m.pet.yoroi.as_mut().filter(|_| m.kind == mk::OKAMI && d > 0.0) else { return (d, None) };
    let before = mk::pet::armor_look(y.dur);
    y.dur = y.dur.saturating_sub(d.ceil() as u16);
    if y.dur == 0 {
        m.pet.yoroi = None;
        return (0.0, Some(YOROI_BROKEN));
    }
    (0.0, (mk::pet::armor_look(y.dur) != before).then_some(YOROI_CRACKED))
}

/// Les bruits de l'armure d'okami (`sound::YOROI`).
pub(crate) const YOROI_ON: u8 = 0;
pub(crate) const YOROI_OFF: u8 = 1;
pub(crate) const YOROI_REPAIRED: u8 = 2;
pub(crate) const YOROI_CRACKED: u8 = 3;
pub(crate) const YOROI_BROKEN: u8 = 4;

/// L'etat visible, s'il a change depuis le dernier envoi.
pub(crate) fn state_change(m: &mut Mob) -> Option<i16> {
    let s = shown_state(m)?;
    (s != m.pet.shown).then(|| {
        m.pet.shown = s;
        s
    })
}

/// Un ecart d'angle, ramene entre -pi et pi.
fn turn(a: f64, b: f64) -> f64 {
    (a - b + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU) - std::f64::consts::PI
}

/// Une case ou l'on peut se tenir (PathType.WALKABLE) : vide, sur un bloc plein qui n'est pas du feuillage, et
/// sans rien qui gene la boite de la creature.
fn walkable(world: &World, kind: shared::mobs::Espece, pos: Vec3) -> bool {
    let c = cell(pos);
    let feet = world.get(c);
    let below = world.get([c[0], c[1] - 1, c[2]]);
    let (hw, h) = mk::size(kind);
    feet.is_some_and(|(b, m)| !blocks::solid(b, m) && !matches!(b, WATER | LAVA | FIRE))
        && below.is_some_and(|(b, m)| blocks::solid(b, m) && !blocks::foliage(b))
        && !overlaps(world, pos, hw, h)
}

/// TamableAnimal.tryToTeleportToOwner : dix essais a 3 blocs au plus du maitre (2 au moins sur un axe), un bloc
/// plus haut ou plus bas.
pub(crate) fn leap_to(world: &World, m: &mut Mob, to: Vec3, rng: &mut Rng) -> bool {
    let base = cell(to);
    for _ in 0..10 {
        let dx = rng.range(-3, 4);
        let dz = rng.range(-3, 4);
        let dy = rng.range(-1, 2);
        if dx.abs() < 2 && dz.abs() < 2 {
            continue;
        }
        let pos = Vec3::new((base[0] + dx) as f64 + 0.5, (base[1] + dy) as f64, (base[2] + dz) as f64 + 0.5);
        if walkable(world, m.kind, pos) {
            m.pos = pos;
            m.vel = Vec3::ZERO;
            m.path.clear();
            return true;
        }
    }
    false
}

impl Server {
    /// L'etat du monde que les compagnons consultent pendant le tick des creatures.
    pub(crate) fn pet_scene(&self) -> Scene {
        let mut scene = Scene::default();
        for (id, c) in self.clients.iter().filter(|(_, c)| c.ready && !c.dead && c.dim == self.dim) {
            let key = owner_key(&c.account);
            if c.mode != shared::rules::SPECTATOR {
                scene.owners.insert(key.clone(), Owner { id: *id, pos: Vec3::from(c.pos), bed: c.sleeping.map(|s| s.0) });
            }
            scene.keys.insert(*id, key);
            scene.poses.insert(*id, (Vec3::from(c.pos), c.yaw, c.pitch));
            scene.hands.insert(*id, (c.held(), c.offhand.map(|st| st.id)));
        }
        scene.bodies = self
            .mobs
            .iter()
            .filter(|m| !mk::vehicle(m.kind) && !mk::spectral(m.kind) && m.hp > 0.0)
            .map(|m| {
                let (hw, h) = m.dims();
                let on_bed = m.pet.relax.then(|| m.pet.owner.as_ref().and_then(|k| scene.owners.get(k)).and_then(|o| o.bed)).flatten();
                // `land` ne sert qu'aux petites umigame (n° 120 : le monde n'est plus lu pour les milliers d'autres).
                let land = m.kind != mk::UMIGAME || m.age >= 0.0 || self.world.get(cell(m.pos)).is_none_or(|(b, _)| b != WATER);
                Body { id: m.id, kind: m.kind, pos: m.pos, hw, h, on_bed, tame: m.pet.owner.is_some(), baby: m.age < 0.0, land }
            })
            .collect();
        scene.blue = self.mobs.iter().filter(|m| m.kind == mk::SHEEP && m.hp > 0.0 && m.pet.variant & 15 == shared::dyes::BLUE).map(|m| (m.id, m.pos)).collect();
        scene
    }

    /// La robe d'un compagnon qui nait la : l'okami prend celle de son biome (gris des cedres, roux des
    /// cerisiers et des erables, blanc des neiges) ; le neko l'une de dix, ou de onze (le neko tout noir) sous la
    /// pleine lune.
    pub(crate) fn pet_variant(&mut self, kind: shared::mobs::Espece, pos: Vec3) -> u8 {
        use shared::gen::Biome;
        match kind {
            // G9 : l'une des neuf robes, selon son pays (voir `climat`).
            mk::OKAMI if self.dim == shared::terre::JAPON => super::climat::okami_robe(self.pays_here(pos)),
            // Le tanuki : sa couleur, selon le climat (voir `shared::dyes::tanuki_color`).
            mk::SHEEP => {
                let climate = match (self.dim, shared::gen::column(self.world.graine(), pos.x.floor() as i32, pos.z.floor() as i32).1) {
                    (0, Biome::Desert | Biome::Volcano | Biome::Bamboo) => shared::dyes::Climate::Warm,
                    (0, Biome::Snow | Biome::Mountain | Biome::Cedar) => shared::dyes::Climate::Cold,
                    _ => shared::dyes::Climate::Temperate,
                };
                let (roll, pink) = (self.rng.next(), self.rng.next());
                shared::dyes::tanuki_color(climate, roll, pink)
            }
            // Le kitsune : blanc dans les neiges, roux ailleurs.
            mk::KITSUNE if self.dim == shared::terre::JAPON => (shared::gen::column(self.world.graine(), pos.x.floor() as i32, pos.z.floor() as i32).1 == Biome::Snow) as u8,
            // Le mejiro : l'une de ses cinq robes.
            mk::MEJIRO => self.rng.range(0, mk::mejiro::VARIANTS as i32) as u8,
            mk::OSANSHOUO => self.rng.range(0, mk::osanshouo::COMMON as i32) as u8,
            mk::NEKO => {
                let full_moon = self.day % 8 == 0;
                self.rng.range(0, if full_moon { mk::NEKO_VARIANTS } else { mk::NEKO_VARIANTS - 1 } as i32) as u8
            }
            _ => 0,
        }
    }

    /// Le neko peut-il se coucher (un futon) ou s'asseoir (coffre ferme, four allume, futon) sur ce bloc : il faut
    /// de l'air au-dessus.
    fn perch_ok(&self, at: [i32; 3], lie: bool) -> bool {
        if !self.world.get([at[0], at[1] + 1, at[2]]).is_some_and(|(b, _)| b == AIR) {
            return false;
        }
        match self.world.get(at).map(|x| x.0) {
            Some(b) if blocks::is_bed(b) => true,
            Some(CHEST) if !lie => !self.clients.values().any(|c| c.window == Win::Chest(at)),
            Some(FURNACE) if !lie => self.world.furnaces.get(&at).is_some_and(|f| f.burn > 0.0),
            _ => false,
        }
    }

    /// Le plus proche des blocs ou se poser, a 8 blocs, a la hauteur des pieds, un bloc plus haut ou plus bas.
    fn find_perch(&self, pos: Vec3, lie: bool) -> Option<[i32; 3]> {
        let c = cell(pos);
        let mut best: Option<([i32; 3], f64)> = None;
        for dy in [0, 1, -1] {
            for dz in -8..=8 {
                for dx in -8..=8 {
                    let at = [c[0] + dx, c[1] + dy, c[2] + dz];
                    let d = Vec3::new(at[0] as f64 + 0.5, at[1] as f64 + 1.0, at[2] as f64 + 0.5).distance(pos);
                    if best.is_none_or(|b| d < b.1) && self.perch_ok(at, lie) {
                        best = Some((at, d));
                    }
                }
            }
        }
        best.map(|b| b.0)
    }

    /// Un neko assis ou couche sur ce coffre l'empeche de s'ouvrir (ChestBlock.isCatSittingOnChest).
    pub(crate) fn cat_on_chest(&self, at: [i32; 3]) -> bool {
        // Sa boite touche la case au-dessus du coffre.
        let (hw, h) = mk::size(mk::NEKO);
        let (x, y, z) = (at[0] as f64, at[1] as f64 + 1.0, at[2] as f64);
        self.mobs.iter().any(|m| {
            m.kind == mk::NEKO
                && m.pos.x + hw > x
                && m.pos.x - hw < x + 1.0
                && m.pos.z + hw > z
                && m.pos.z - hw < z + 1.0
                && m.pos.y < y + 1.0
                && m.pos.y + h > y
                && (m.pet.sitting || m.pet.perch.is_some_and(|q| q.reached && q.at == at))
        })
    }

    /// Clic droit sur un compagnon (Wolf.mobInteract, Cat.mobInteract). Vrai s'il a ete traite.
    pub(crate) fn pet_interact(&mut self, id: u32, mob_id: u32) -> bool {
        let Some(c) = self.clients.get(&id) else { return false };
        let key = owner_key(&c.account);
        let creative = c.mode == shared::rules::CREATIVE;
        let item = c.held();
        let (eye, dead) = (c.eye(), c.dead);
        let Some(m) = self.mobs.iter().find(|m| m.id == mob_id && mk::tamable(m.kind)) else { return false };
        if dead || eye.distance(m.pos) > 6.0 {
            return true;
        }
        if m.kind == mk::MEJIRO {
            return self.mejiro_interact(id, mob_id);
        }
        let food = item.is_some_and(|h| mk::food(m.kind, h));
        let nutrition = item.and_then(items::food).unwrap_or(1.0);
        let mine = m.pet.owner.as_deref() == Some(key.as_str());
        let (kind, tame, hp, max, anger, collar) = (m.kind, m.tame(), m.hp, m.max_hp(), m.pet.anger, m.pet.collar);
        let (at, adult, armored) = (m.pos, m.age >= 0.0, m.pet.yoroi.is_some());
        let worn = m.pet.yoroi.is_some_and(|y| y.dur < items::max_dur(items::OKAMI_YOROI));
        let dye = item.and_then(shared::dyes::dye_color);
        let lucky = self.rng.range(0, 3) == 0;
        let mut said: Option<&str> = None;
        let eat = match (kind, tame) {
            // Un okami sauvage, un os, pas en colere : une chance sur trois.
            (mk::OKAMI, false) if item == Some(items::BONE) && anger == 0 => {
                said = Some(if lucky { "L'ōkami vous a adopté" } else { "L'ōkami se méfie encore" });
                if lucky {
                    self.tame_pet_mob(mob_id, key);
                }
                true
            }
            // Un neko sauvage, du poisson cru : une chance sur trois ; nourri, il ne s'en va plus.
            (mk::NEKO, false) if food => {
                said = Some(if lucky { "Le neko vous a adopté" } else { "Le neko se méfie encore" });
                if let Some(m) = self.mobs.iter_mut().find(|m| m.id == mob_id) {
                    m.pet.kept = true;
                }
                if lucky {
                    self.tame_pet_mob(mob_id, key);
                }
                true
            }
            // Son maitre lui teint son collier d'une autre couleur (Wolf.mobInteract, Cat.mobInteract) ; l'okami
            // blesse prefere d'abord sa nourriture.
            (mk::OKAMI, true) | (mk::NEKO, true) if mine && dye.is_some_and(|d| d != collar) && !(kind == mk::OKAMI && food && hp < max) => {
                if let Some(m) = self.mobs.iter_mut().find(|m| m.id == mob_id) {
                    m.pet.collar = dye.unwrap_or(collar);
                    m.pet.kept = true;
                }
                true
            }
            // La meme couleur : rien ne se passe (il ne s'assied pas).
            (mk::OKAMI, true) | (mk::NEKO, true) if mine && dye.is_some() && !(kind == mk::OKAMI && food && hp < max) => return true,
            // Son maitre lui passe une armure d'okami, s'il est adulte et n'en porte pas (Wolf.mobInteract).
            (mk::OKAMI, true) if mine && item == Some(items::OKAMI_YOROI) && adult && !armored => {
                let held = self.clients.get(&id).and_then(|c| c.inv[c.sel]);
                if let (Some(st), Some(m)) = (held, self.mobs.iter_mut().find(|m| m.id == mob_id)) {
                    m.pet.yoroi = Some(Stack { n: 1, ..st });
                    m.pet.kept = true;
                }
                self.sound(cell(at), shared::proto::sound::YOROI, YOROI_ON);
                true
            }
            // Les ciseaux la lui otent ; elle tombe a terre, les ciseaux s'usent.
            (mk::OKAMI, true) if mine && item == Some(items::SHEARS) && armored => {
                let Some(y) = self.mobs.iter_mut().find(|m| m.id == mob_id).and_then(|m| m.pet.yoroi.take()) else { return true };
                self.spawn_drop(at + Vec3::Y * 0.6, Vec3::Y * 2.0, y, 0.5);
                self.sound(cell(at), shared::proto::sound::YOROI, YOROI_OFF);
                self.wear_held(id);
                self.emaki_event(id, shared::emaki::ev::REMOVE_WOLF_ARMOR);
                return true;
            }
            // Une ecaille de senzankō repare son armure usee de 8 points.
            (mk::OKAMI, true) if mine && item == Some(items::SENZANKO_UROKO) && worn => {
                if let Some(y) = self.mobs.iter_mut().find(|m| m.id == mob_id).and_then(|m| m.pet.yoroi.as_mut()) {
                    y.dur = (y.dur + 8).min(items::max_dur(items::OKAMI_YOROI));
                }
                self.sound(cell(at), shared::proto::sound::YOROI, YOROI_REPAIRED);
                self.emaki_event(id, shared::emaki::ev::REPAIR_WOLF_ARMOR);
                true
            }
            // Blesse, il se soigne : l'okami de deux fois la valeur nourrissante (de n'importe qui), le neko d'une
            // fois (de son maitre).
            (mk::OKAMI, true) | (mk::NEKO, true) if food && hp < max && (kind == mk::OKAMI || mine) => {
                let heal = if kind == mk::OKAMI { 2.0 * nutrition } else { nutrition };
                if let Some(m) = self.mobs.iter_mut().find(|m| m.id == mob_id) {
                    m.hp = (m.hp + heal).min(max);
                }
                true
            }
            _ => {
                let Some(m) = self.mobs.iter_mut().find(|m| m.id == mob_id) else { return true };
                if food && m.age < 0.0 && !m.age_lock {
                    // Comme les autres animaux : la nourriture fait grandir un petit, donne l'envie a un adulte.
                    m.mange_et_grandit();
                    true
                } else if food && m.age >= 0.0 && m.love <= 0.0 && m.breed_cd <= 0.0 {
                    m.love = mk::LOVE_TIME;
                    said = Some("L'animal est pret a se reproduire");
                    true
                } else if mine {
                    // Son maitre le fait s'asseoir ou se relever.
                    m.pet.sitting = !m.pet.sitting;
                    m.target = None;
                    m.pet.prey = None;
                    m.pet.perch = None;
                    m.path.clear();
                    false
                } else {
                    return true;
                }
            }
        };
        if eat && !creative {
            if let Some(c) = self.clients.get_mut(&id) {
                if let Some(st) = c.inv[c.sel] {
                    c.inv[c.sel] = if st.n > 1 { Some(Stack { n: st.n - 1, ..st }) } else { None };
                    c.inv_dirty = true;
                }
            }
        }
        if let Some(text) = said {
            self.info(id, text);
        }
        true
    }

    /// L'apprivoisement reussi : le maitre, assis, plus de cible, un collier rouge ; l'okami monte a 40 PV.
    pub(crate) fn tame_pet_mob(&mut self, mob_id: u32, key: String) {
        let Some(m) = self.mobs.iter_mut().find(|m| m.id == mob_id) else { return };
        let (kind, variant) = (m.kind, m.pet.variant);
        let tamer = self.clients.iter().find(|(_, c)| owner_key(&c.account) == key).map(|(id, _)| *id);
        m.pet.owner = Some(key);
        m.pet.sitting = true;
        m.pet.collar = RED_COLLAR;
        m.pet.prey = None;
        m.pet.anger = 0;
        m.pet.anger_at = None;
        m.target = None;
        m.path.clear();
        m.panic = 0.0;
        m.pet.tempted = false;
        m.pet.bait = None;
        m.pet.kept = true;
        if m.kind == mk::OKAMI {
            m.hp = mk::OKAMI_TAME_HP;
        }
        // L'emaki du maitre : un animal apprivoise, et les robes des neko et des okami.
        if let Some(t) = tamer {
            self.emaki_tame(t, kind);
            match kind {
                mk::NEKO => self.emaki_set(t, shared::emaki::set::NEKO, variant as usize),
                mk::OKAMI => self.emaki_set(t, shared::emaki::set::OKAMI, variant as usize),
                _ => {}
            }
        }
    }

    /// Un compagnon blesse (Wolf.hurtServer, HurtByTargetGoal) : l'okami se releve et prend en chasse qui l'a
    /// blesse (jamais son maitre), puis ameute les okami a 16 blocs (10 de haut) sans cible, sauvages comme lui
    /// ou du meme maitre, et qui ne sont pas les compagnons de l'agresseur.
    pub(crate) fn pet_struck(&mut self, mob_id: u32, foe: Foe) {
        let Some(m) = self.mobs.iter().find(|m| m.id == mob_id && m.kind == mk::OKAMI) else { return };
        let (pos, owner) = (m.pos, m.pet.owner.clone());
        let foe_key = match foe {
            Foe::Player(p) => {
                let Some(c) = self.clients.get(&p) else { return };
                if shared::rules::invulnerable(c.mode) {
                    // Un createur peut le frapper sans le facher ; il se releve tout de meme.
                    if let Some(m) = self.mobs.iter_mut().find(|m| m.id == mob_id) {
                        m.pet.sitting = false;
                    }
                    return;
                }
                Some(owner_key(&c.account))
            }
            Foe::Mob(o) => self.mobs.iter().find(|x| x.id == o).and_then(|x| x.pet.owner.clone()),
        };
        if let Some(m) = self.mobs.iter_mut().find(|m| m.id == mob_id) {
            m.pet.sitting = false;
        }
        if foe == Foe::Mob(mob_id) || (owner.is_some() && owner == foe_key && matches!(foe, Foe::Player(_))) {
            return;
        }
        let ids: Vec<u32> = self
            .mobs
            .iter()
            .filter(|o| {
                o.id == mob_id
                    || (o.kind == mk::OKAMI
                        && o.target.is_none()
                        && o.pet.prey.is_none()
                        && !o.pet.sitting
                        && o.pet.owner == owner
                        && !(o.pet.owner.is_some() && o.pet.owner == foe_key && matches!(foe, Foe::Player(_)))
                        && Vec3::new(o.pos.x - pos.x, 0.0, o.pos.z - pos.z).length() <= 16.0
                        && (o.pos.y - pos.y).abs() <= 10.0)
            })
            .map(|o| o.id)
            .collect();
        for id in ids {
            if Foe::Mob(id) != foe {
                self.aim_pet(id, foe);
            }
        }
    }

    /// Le compagnon prend `foe` pour cible, et se met en colere 20 a 39 secondes.
    fn aim_pet(&mut self, mob_id: u32, foe: Foe) {
        let anger = self.rng.range(400, 781);
        let Some(m) = self.mobs.iter_mut().find(|m| m.id == mob_id) else { return };
        match foe {
            Foe::Player(p) => {
                m.target = Some(p);
                m.pet.anger_at = Some(p);
                m.pet.prey = None;
            }
            Foe::Mob(o) => {
                m.pet.prey = Some(o);
                m.target = None;
                m.pet.anger_at = None;
            }
        }
        m.pet.anger = anger;
        m.pet.following = false;
        m.path.clear();
    }

    /// Les okami d'un maitre (apprivoises, debout, a 16 blocs de la cible) defendent leur maitre contre qui l'a
    /// blesse, et attaquent ce qu'il frappe (OwnerHurtByTargetGoal, OwnerHurtTargetGoal), sauf ce que
    /// Wolf.wantsToAttack ecarte : la lanterne hantee, les okami du meme maitre, les compagnons apprivoises, et les
    /// joueurs quand le combat entre joueurs est coupe.
    pub(crate) fn pets_rally(&mut self, owner_cid: u32, foe: Foe) {
        let Some(c) = self.clients.get(&owner_cid) else { return };
        if c.dim != self.dim {
            return;
        }
        let key = owner_key(&c.account);
        let at = match foe {
            Foe::Player(p) => {
                let pvp = self.pvp && self.game.on(shared::gamerules::PVP);
                match self.clients.get(&p) {
                    Some(v) if pvp && p != owner_cid && v.dim == self.dim && !v.dead && !shared::rules::invulnerable(v.mode) => Vec3::from(v.pos),
                    _ => return,
                }
            }
            Foe::Mob(o) => match self.mobs.iter().find(|x| x.id == o) {
                Some(x) if x.kind == mk::BOMBYX || mk::vehicle(x.kind) || x.hp <= 0.0 => return,
                Some(x) if x.kind == mk::OKAMI && x.pet.owner.as_deref() == Some(key.as_str()) => return,
                Some(x) if x.kind != mk::OKAMI && x.tame() => return,
                Some(x) => x.pos,
                None => return,
            },
        };
        let ids: Vec<u32> = self
            .mobs
            .iter()
            .filter(|m| m.kind == mk::OKAMI && m.pet.owner.as_deref() == Some(key.as_str()) && !m.pet.sitting && m.pos.distance(at) <= 16.0 && Foe::Mob(m.id) != foe)
            .map(|m| m.id)
            .collect();
        for id in ids {
            self.aim_pet(id, foe);
        }
    }

    /// La morsure d'un okami sur une creature : l'armure retient le coup, la creature recule ; un animal s'enfuit ;
    /// l'experience et le butin d'une proie tuee vont au maitre.
    pub(super) fn mob_bite(&mut self, victim: u32, dmg: f64, dir: Vec3, biter: u32) {
        let Some(b) = self.mobs.iter().find(|m| m.id == biter) else { return };
        let from = b.pos;
        let owner = b.pet.owner.as_ref().and_then(|k| self.clients.iter().find(|(_, c)| owner_key(&c.account) == *k).map(|(id, _)| *id));
        let Some(m) = self.mobs.iter_mut().find(|m| m.id == victim && m.hp > 0.0) else { return };
        if m.hurt_cd > 0.0 {
            return;
        }
        let d = super::taken(m, items::mitigate(dmg, m.armor_pts(), m.attrs.value(shared::zokusei::ARMOR_TOUGHNESS, 0.0)));
        m.hp -= d;
        m.hurt_cd = 0.5;
        m.vel += dir * 7.0 + Vec3::Y * 4.5;
        if let Some(o) = owner {
            m.slayer = Some((o, 0));
        }
        if !mk::hostile(m.kind) && m.kind != mk::OKAMI {
            m.panic = 4.0;
            m.flee_from = from;
        }
        let kind = m.kind;
        self.broadcast(ServerMsg::MobHurt { id: victim }, None);
        if kind == mk::OKAMI {
            self.pet_struck(victim, Foe::Mob(biter));
        }
        self.steed_struck(victim, Foe::Mob(biter));
    }

    /// Le reveil d'un joueur (Cat.CatRelaxOnOwnerGoal.stop) : ses neko se levent du futon ; s'il a dormi 100
    /// ticks et que c'est le matin, chacun lui laisse un cadeau sept fois sur dix (une peau, une patte de tanuki,
    /// une volaille crue, une plume, de la chair d'oni, de la ficelle ; plus rarement un voile de yurei), apres
    /// un petit saut au hasard (5 blocs, 2 de haut).
    pub(crate) fn cat_gifts(&mut self, owner_cid: u32, slept: u32) {
        let Some(c) = self.clients.get(&owner_cid) else { return };
        let key = owner_key(&c.account);
        let back = self.dim;
        self.enter(0);
        let morning = self.time < 0.02 || self.time > 0.985;
        let cats: Vec<u32> = self.mobs.iter().filter(|m| m.kind == mk::NEKO && m.pet.relax && m.pet.owner.as_deref() == Some(key.as_str())).map(|m| m.id).collect();
        for id in cats {
            let gift = slept >= crate::sommeil::SLEEP_TICKS && morning && self.rng.d() < 0.7;
            let (dx, dy, dz) = (self.rng.range(-5, 6), self.rng.range(-2, 3), self.rng.range(-5, 6));
            let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) else { continue };
            m.pet.relax = false;
            m.pet.on_bed = 0;
            m.path.clear();
            if !gift {
                continue;
            }
            // Entity.randomTeleport : le point tire, descendu jusqu'au sol.
            let mut to = Vec3::new((cell(m.pos)[0] + dx) as f64 + 0.5, (cell(m.pos)[1] + dy) as f64, (cell(m.pos)[2] + dz) as f64 + 0.5);
            let mut steps = 0;
            while steps < 8 && !self.world.get(cell(to - Vec3::Y)).is_some_and(|(b, bm)| blocks::solid(b, bm)) {
                to.y -= 1.0;
                steps += 1;
            }
            let (hw, h) = mk::size(mk::NEKO);
            if self.world.get(cell(to - Vec3::Y)).is_some_and(|(b, bm)| blocks::solid(b, bm)) && !overlaps(&self.world, to, hw, h) {
                m.pos = to;
                m.vel = Vec3::ZERO;
            }
            let (at, yaw) = (m.pos, m.yaw);
            let roll = self.rng.range(0, 62);
            let item = match roll {
                0..10 => items::USAGI_HIDE,
                10..20 => items::USAGI_FOOT,
                20..30 => items::RAW_BIRD,
                30..40 => items::FEATHER,
                40..50 => items::ROTTEN,
                50..60 => items::STRING,
                _ => items::YUREI_VEIL,
            };
            // Devant lui.
            self.spawn_drop(at + Vec3::new(yaw.sin(), 0.0, yaw.cos()), Vec3::ZERO, Stack::new(item, 1), 0.5);
        }
        self.enter(back);
    }

    /// CatSpawner : toutes les 1200 ticks, pres d'un joueur tire au sort, un point a 8 a 32 blocs ; s'il est
    /// dans un village (quatre villageois au moins a 48 blocs, la ou Minecraft compte plus de quatre lits) et que
    /// moins de cinq neko rodent a 48 blocs (8 de haut), un neko errant y nait, sur le sol.
    pub(crate) fn cat_spawner(&mut self) {
        if self.dim != shared::terre::JAPON || self.tick % 1200 != 0 {
            return;
        }
        let players: Vec<Vec3> = self.clients.values().filter(|c| c.ready && !c.dead && c.dim == shared::terre::JAPON && c.mode != shared::rules::SPECTATOR).map(|c| Vec3::from(c.pos)).collect();
        if players.is_empty() {
            return;
        }
        let p = players[self.rng.range(0, players.len() as i32) as usize];
        let side = |rng: &mut Rng| (8 + rng.range(0, 24)) * if rng.chance(0.5) { -1 } else { 1 };
        let (dx, dz) = (side(&mut self.rng), side(&mut self.rng));
        let (x, z) = (p.x.floor() as i32 + dx, p.z.floor() as i32 + dz);
        if !self.world.chunks.contains_key(&(x >> 4, z >> 4)) {
            return;
        }
        let Some(top) = self.top_solid(x, z) else { return };
        let pos = Vec3::new(x as f64 + 0.5, top as f64 + 1.0, z as f64 + 0.5);
        let villagers = self.mobs.iter().filter(|m| m.kind == mk::VILLAGER && m.pos.distance(pos) <= 48.0).count();
        let cats = self.mobs.iter().filter(|m| m.kind == mk::NEKO && (m.pos.x - pos.x).abs() <= 48.0 && (m.pos.z - pos.z).abs() <= 48.0 && (m.pos.y - pos.y).abs() <= 8.0).count();
        if villagers < 4 || cats >= 5 || !self.fits(mk::NEKO, pos) || self.world.get([x, top, z]).is_some_and(|(b, _)| matches!(b, WATER | LAVA)) {
            return;
        }
        self.spawn_mob(mk::NEKO, pos, 0.0, mk::max_hp(mk::NEKO));
    }

    /// La mort d'un compagnon apprivoise est annoncee a son maitre.
    pub(super) fn pet_died(&self, m: &Mob) {
        let Some(key) = m.pet.owner.as_ref() else { return };
        let Some((id, _)) = self.clients.iter().find(|(_, c)| owner_key(&c.account) == *key) else { return };
        let what = if m.kind == mk::OKAMI { "Votre ōkami est mort" } else { "Votre neko est mort" };
        self.info(*id, what);
    }
}

impl crate::tour::Tour<'_> {
    /// Un tick de compagnon. Renvoie ce qu'il veut faire (vitesse voulue, regard) quand l'un de ses buts propres
    /// l'emporte ; sinon la vie animale commune suit (partenaire, flanerie), et le combat commun quand il a un
    /// joueur pour cible.
    pub(super) fn pet_step(&mut self, m: &mut Mob, scene: &Scene, players: &[(u32, Vec3, Option<shared::items::Id>, bool)], speed: f64, paths: &mut u32, acts: &mut Vec<Act>) -> Option<(Vec3, Option<Vec3>)> {
        let difficulty = self.srv.rules.difficulty;
        let okami = m.kind == mk::OKAMI;
        m.pet.lived = m.pet.lived.saturating_add(1);
        m.pet.calm = (m.pet.calm - 1).max(0);
        m.pet.lie_cd -= 1;
        m.pet.sit_cd -= 1;
        m.pet.recalc -= 1;
        let owner = m.pet.owner.as_ref().and_then(|k| scene.owners.get(k));
        let range = mk::follow_range(m.kind);
        // Le joueur combattu : present, vulnerable, a portee de suivi.
        if let Some(t) = m.target {
            if !players.iter().any(|p| p.0 == t && !p.3 && p.1.distance(m.pos) <= range) {
                m.target = None;
                m.path.clear();
            }
        }
        // La creature combattue : vivante et a portee ; morte, la colere tombe.
        if let Some(prey) = m.pet.prey {
            match scene.body(prey) {
                None => {
                    m.pet.prey = None;
                    m.pet.anger = 0;
                    m.path.clear();
                }
                Some(b) if b.pos.distance(m.pos) > range => {
                    m.pet.prey = None;
                    m.path.clear();
                }
                _ => {}
            }
        }
        // La colere dure tant qu'il a une cible, puis retombe ; tant qu'elle dure, il reprend en chasse le joueur
        // qui l'a fache des qu'il le revoit a 16 blocs.
        if m.target.is_none() && m.pet.prey.is_none() && m.pet.anger > 0 {
            m.pet.anger -= 1;
            if m.pet.anger == 0 {
                m.pet.anger_at = None;
            } else if let Some(a) = m.pet.anger_at.filter(|_| !m.pet.sitting) {
                let eye = m.pos + Vec3::Y * 0.7;
                if players.iter().any(|p| p.0 == a && !p.3 && p.1.distance(m.pos) <= range && shared::path::sees(&self.srv.world, eye, p.1 + Vec3::Y * 1.62)) {
                    m.target = Some(a);
                }
            }
        }
        if m.pet.sitting {
            // Assis : il ne bouge plus.
            m.path.clear();
            m.pet.following = false;
            m.pet.relax = false;
            m.pet.perch = None;
            return Some((Vec3::ZERO, None));
        }
        if m.target.is_some() {
            return None;
        }
        // La chasse (une cible a part, qui passe avant le maitre) : une chance sur dix par tick de choisir la proie la
        // plus proche a 16 blocs : le tanuki et l'usagi pour l'okami sauvage, le samourai squelette pour tous les
        // okami ; l'usagi pour le neko sauvage (NonTameRandomTargetGoal).
        if m.pet.prey.is_none() && self.rng.range(0, 10) == 0 {
            let wild = m.pet.owner.is_none();
            // L'okami sauvage chasse aussi le petit umigame sur la plage (Wolf : NonTameRandomTargetGoal, Turtle).
            let hunts = |b: &Body| {
                let k = b.kind;
                if okami { (wild && shared::betes::fiche(m.skin).is_none() && (matches!(k, mk::SHEEP | mk::USAGI | mk::KITSUNE) || (k == mk::UMIGAME && b.baby && b.land))) || mk::bone_kind(k) } else { wild && k == mk::USAGI }
            };
            let prey = scene
                .bodies
                .iter()
                .filter(|b| b.id != m.id && hunts(b) && b.pos.distance(m.pos) <= range)
                .min_by(|a, b| a.pos.distance(m.pos).total_cmp(&b.pos.distance(m.pos)))
                .map(|b| b.id);
            if let Some(prey) = prey {
                m.pet.prey = Some(prey);
                m.pet.anger = if okami { self.rng.range(400, 781) } else { 0 };
                m.pet.following = false;
                m.path.clear();
            }
        }
        // La creature combattue : il la poursuit, bondit, mord.
        if let Some(b) = m.pet.prey.and_then(|id| scene.body(id)) {
            let to = Vec3::new(b.pos.x - m.pos.x, 0.0, b.pos.z - m.pos.z);
            let flat = to.length();
            let dir = to.normalize_or_zero();
            let want = if flat > 0.5 { steer(&self.srv.world, m, b.pos, speed, difficulty, &mut self.rng, paths) } else { Vec3::ZERO };
            if m.on_ground && (2.0..4.0).contains(&flat) && self.rng.range(0, 5) == 0 {
                m.vel = dir * 8.0 + Vec3::new(m.vel.x, 0.0, m.vel.z) * 0.2 + Vec3::Y * 8.0;
            }
            // L'allonge : la boite elargie de 0,83 de chaque cote (isWithinMeleeAttackRange).
            let (hw, h) = m.dims();
            let reach = hw + b.hw + 0.83;
            let d = b.pos - m.pos;
            if d.x.abs() < reach && d.z.abs() < reach && d.y < h && d.y > -b.h && m.atk_cd <= 0.0 {
                m.atk_cd = 1.0;
                acts.push(Act::Bite(b.id, m.melee(), dir, m.id));
            }
            return Some((want, Some(dir)));
        }
        if !okami {
            return self.neko_step(m, scene, owner, speed, paths);
        }
        // Suivre le maitre.
        if let Some(o) = owner {
            if let Some(w) = self.follow_owner(m, o, 2.0, speed, paths) {
                return Some(w);
            }
        }
        None
    }

    /// FollowOwnerGoal : des 10 blocs, il marche vers son maitre jusqu'a `stop` ; toutes les 10 ticks, au-dela
    /// de 12 blocs, il le rejoint d'un bond.
    fn follow_owner(&mut self, m: &mut Mob, o: &Owner, stop: f64, speed: f64, paths: &mut u32) -> Option<(Vec3, Option<Vec3>)> {
        // En laisse, il ne suit ni ne rejoint son maitre (TamableAnimal.unableToMoveToOwner).
        if m.leash.to.is_some() {
            m.pet.following = false;
            return None;
        }
        let d2 = m.pos.distance_squared(o.pos);
        if !m.pet.following && d2 >= 100.0 {
            m.pet.following = true;
            m.pet.recalc = 0;
        }
        if !m.pet.following {
            return None;
        }
        if d2 <= stop * stop {
            m.pet.following = false;
            m.path.clear();
            return None;
        }
        if m.pet.recalc <= 0 {
            m.pet.recalc = 10;
            if d2 >= 144.0 && leap_to(&self.srv.world, m, o.pos, &mut self.rng) {
                return Some((Vec3::ZERO, None));
            }
        }
        let want = steer(&self.srv.world, m, o.pos, speed, self.srv.rules.difficulty, &mut self.rng, paths);
        Some((want, None))
    }

    /// Le neko : fuir ou approcher le joueur (sauvage), rejoindre son maitre endormi, se coucher, suivre, s'asseoir.
    fn neko_step(&mut self, m: &mut Mob, scene: &Scene, owner: Option<&Owner>, speed: f64, paths: &mut u32) -> Option<(Vec3, Option<Vec3>)> {
        let difficulty = self.srv.rules.difficulty;
        if m.pet.owner.is_none() {
            // Le poisson cru le tente (TemptGoal, a 10 blocs) ; le moindre geste a moins de 6 blocs l'effarouche.
            m.pet.tempted = false;
            if m.pet.calm == 0 {
                let lure = scene
                    .hands
                    .iter()
                    .filter(|(_, (a, b))| a.is_some_and(|h| mk::food(mk::NEKO, h)) || b.is_some_and(|h| mk::food(mk::NEKO, h)))
                    .filter_map(|(id, _)| scene.poses.get(id).map(|p| (*id, *p)))
                    .filter(|(id, p)| p.0.distance(m.pos) < m.tempt_range() && scene.owners.values().any(|o| o.id == *id))
                    .min_by(|a, b| a.1 .0.distance(m.pos).total_cmp(&b.1 .0.distance(m.pos)));
                if let Some((_, (at, yaw, pitch))) = lure {
                    let five = 5f64.to_radians();
                    let spooked = match m.pet.bait {
                        Some((p0, y0, x0)) if at.distance_squared(m.pos) < 36.0 => {
                            at.distance_squared(p0) > 0.01 || turn(yaw, y0).abs() > five || (pitch - x0).abs() > five
                        }
                        _ => false,
                    };
                    if spooked {
                        m.pet.calm = 100;
                        m.pet.bait = None;
                    } else {
                        let p0 = match m.pet.bait {
                            Some((p0, _, _)) if at.distance_squared(m.pos) < 36.0 => p0,
                            _ => at,
                        };
                        m.pet.bait = Some((p0, yaw, pitch));
                        m.pet.tempted = true;
                        // L'approche elle-meme suit la vie animale commune (TemptGoal, 0,6).
                        return None;
                    }
                } else {
                    m.pet.bait = None;
                }
            }
            // Sinon il fuit le joueur qu'il voit a 16 blocs (ni createur ni spectateur).
            let eye = m.pos + Vec3::Y * 0.6;
            let threat = scene
                .owners
                .values()
                .filter(|o| self.srv.clients.get(&o.id).is_some_and(|c| !shared::rules::invulnerable(c.mode)))
                .map(|o| (o.pos, o.pos.distance(m.pos)))
                .filter(|(p, d)| *d < 16.0 && shared::path::sees(&self.srv.world, eye, *p + Vec3::Y * 1.62))
                .min_by(|a, b| a.1.total_cmp(&b.1));
            if let Some((p, d)) = threat {
                let away = Vec3::new(m.pos.x - p.x, 0.0, m.pos.z - p.z).normalize_or_zero();
                return Some((away * speed * mk::pace(if d < 7.0 { 1.33 } else { 0.8 }), None));
            }
            return None;
        }
        // Le maitre dort a 10 blocs : il le rejoint sur son futon (s'il n'y a pas deja un autre neko), le regarde,
        // puis se couche (CatRelaxOnOwnerGoal).
        if let Some((o, bed)) = owner.and_then(|o| o.bed.map(|b| (o, b))) {
            let taken = scene.bodies.iter().any(|b| b.id != m.id && b.on_bed == Some(bed));
            if (m.pet.relax || m.pos.distance_squared(o.pos) <= 100.0) && !taken {
                m.pet.relax = true;
                m.pet.perch = None;
                m.pet.following = false;
                let to = Vec3::new(o.pos.x - m.pos.x, 0.0, o.pos.z - m.pos.z).normalize_or_zero();
                if m.pos.distance_squared(o.pos) < 2.5 {
                    m.pet.on_bed += 1;
                    return Some((Vec3::ZERO, (m.pet.on_bed <= 16).then_some(to)));
                }
                m.pet.on_bed = 0;
                let want = steer(&self.srv.world, m, o.pos, speed * mk::pace(1.1), difficulty, &mut self.rng, paths);
                return Some((want, None));
            }
        }
        if owner.and_then(|o| o.bed).is_none() {
            m.pet.relax = false;
            m.pet.on_bed = 0;
        }
        // Se coucher sur un futon (essaye toutes les 40 ticks), avant de suivre son maitre.
        if m.pet.perch.is_none_or(|q| !q.lie) && m.pet.lie_cd <= 0 {
            m.pet.lie_cd = 40;
            if let Some(at) = self.find_perch(m.pos, true) {
                m.pet.perch = Some(self.new_perch(at, true));
            }
        }
        if m.pet.perch.is_some_and(|q| q.lie) {
            if let Some(w) = self.perch_step(m, speed * mk::pace(1.1), paths) {
                return Some(w);
            }
        }
        if let Some(o) = owner {
            if let Some(w) = self.follow_owner(m, o, 5.0, speed, paths) {
                m.pet.perch = None;
                return Some(w);
            }
        }
        // S'asseoir sur un coffre, un four allume, un futon (toutes les 200 a 400 ticks).
        if m.pet.perch.is_none() && m.pet.sit_cd <= 0 {
            m.pet.sit_cd = 200 + self.rng.range(0, 200);
            if let Some(at) = self.find_perch(m.pos, false) {
                m.pet.perch = Some(self.new_perch(at, false));
            }
        }
        if m.pet.perch.is_some() {
            return self.perch_step(m, speed * mk::pace(0.8), paths);
        }
        None
    }

    fn new_perch(&mut self, at: [i32; 3], lie: bool) -> Perch {
        // MoveToBlockGoal : il y reste de 1200 a 3600 ticks.
        let r = self.rng.range(0, 1200) + 1200;
        Perch { at, lie, t: 0, stay: self.rng.range(0, r) + 1200, reached: false }
    }

    /// Aller au bloc choisi et y rester (MoveToBlockGoal : arrive a moins d'un bloc du dessus, abandon apres 1200
    /// ticks d'essai).
    fn perch_step(&mut self, m: &mut Mob, speed: f64, paths: &mut u32) -> Option<(Vec3, Option<Vec3>)> {
        let mut q = m.pet.perch?;
        if !self.perch_ok(q.at, q.lie) {
            m.pet.perch = None;
            return None;
        }
        let top = Vec3::new(q.at[0] as f64 + 0.5, q.at[1] as f64 + 1.0, q.at[2] as f64 + 0.5);
        // Pose dessus : a moins d'un bloc du centre de la case au-dessus, les pieds au sol (pas en plein saut).
        q.reached = m.on_ground && m.pos.distance(top + Vec3::Y * 0.5) < 1.0;
        let want = if q.reached {
            q.t -= 1;
            Vec3::ZERO
        } else {
            q.t += 1;
            steer(&self.srv.world, m, top, speed, self.srv.rules.difficulty, &mut self.rng, paths)
        };
        if q.t > 1200 || q.t < -q.stay {
            m.pet.perch = None;
            return None;
        }
        m.pet.perch = Some(q);
        Some((want, None))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;

    /// Une prairie de pierre a ciel ouvert, et un joueur au milieu.
    fn meadow() -> (Server, mpsc::Receiver<ServerMsg>) {
        let mut srv = Server::new(7, None);
        for dz in -3..=3 {
            for dx in -3..=3 {
                srv.world.ensure((dx, dz));
            }
        }
        for dz in -40..=40 {
            for dx in -40..=40 {
                srv.world.set([8 + dx, 299, 8 + dz], STONE, 0);
                for dy in 0..=6 {
                    srv.world.set([8 + dx, 300 + dy, 8 + dz], AIR, 0);
                }
            }
        }
        srv.world.updates.clear();
        srv.spawning = false;
        let (tx, rx) = mpsc::channel();
        let mut c = Client::new(tx, [8.5, 300.0, 8.5]);
        c.ready = true;
        c.account = [7; 16];
        // Le bras revenu en garde : le premier coup porte pleinement.
        c.last_hit = Instant::now() - std::time::Duration::from_secs(5);
        srv.clients.insert(1, c);
        (srv, rx)
    }

    fn spawn(srv: &mut Server, kind: shared::mobs::Espece, at: Vec3) -> u32 {
        let id = srv.next_drop;
        srv.spawn_mob(kind, at, 0.0, mk::max_hp(kind));
        id
    }

    fn mob(srv: &Server, id: u32) -> &Mob {
        srv.mobs.iter().find(|m| m.id == id).expect("creature")
    }

    fn hold(srv: &mut Server, id: shared::items::Id, n: u8) {
        let c = srv.clients.get_mut(&1).unwrap();
        c.inv[c.sel] = Some(Stack::new(id, n));
    }

    #[test]
    fn a_bone_tames_the_okami_who_sits_heals_and_stands_on_command() {
        let (mut srv, _rx) = meadow();
        let w = spawn(&mut srv, mk::OKAMI, Vec3::new(10.5, 300.0, 8.5));
        assert_eq!(mob(&srv, w).hp, 8.0);
        hold(&mut srv, items::BONE, 64);
        let mut tries = 0;
        while !mob(&srv, w).tame() {
            srv.interact(1, w);
            tries += 1;
            assert!(tries < 60, "un os sur trois apprivoise");
        }
        let m = mob(&srv, w);
        assert!(m.pet.sitting, "il s'assied");
        assert_eq!(m.hp, 40.0, "il passe a 40 PV");
        assert_eq!(m.max_hp(), 40.0);
        assert_eq!(m.pet.collar, RED_COLLAR);
        assert_eq!(srv.clients[&1].inv[0].map(|s| s.n), Some(64 - tries as u8), "un os par essai");
        let state = shown_state(m).unwrap();
        assert!(state & mk::pet::SITTING != 0 && state & mk::pet::TAME != 0);
        assert_eq!(mk::pet::collar(state), RED_COLLAR);
        // La main vide : il se releve, puis se rassied.
        srv.clients.get_mut(&1).unwrap().inv[0] = None;
        srv.interact(1, w);
        assert!(!mob(&srv, w).pet.sitting);
        srv.interact(1, w);
        assert!(mob(&srv, w).pet.sitting);
        // Blesse, la viande le soigne de deux fois sa valeur nourrissante.
        srv.mobs.iter_mut().find(|m| m.id == w).unwrap().hp = 20.0;
        hold(&mut srv, items::COOKED_MEAT, 1);
        srv.interact(1, w);
        let gain = 2.0 * items::food(items::COOKED_MEAT).unwrap();
        assert_eq!(mob(&srv, w).hp, 20.0 + gain);
        assert!(srv.clients[&1].inv[0].is_none(), "la viande est mangee");
        // Un coup le releve.
        srv.mobs.iter_mut().find(|m| m.id == w).unwrap().hurt_cd = 0.0;
        srv.pet_struck(w, Foe::Player(1));
        assert!(!mob(&srv, w).pet.sitting, "frappe, il se releve");
        assert_eq!(mob(&srv, w).target, None, "son maitre ne le fache pas");
    }

    #[test]
    fn a_tame_okami_follows_and_leaps_to_its_master() {
        let (mut srv, _rx) = meadow();
        let w = spawn(&mut srv, mk::OKAMI, Vec3::new(10.5, 300.0, 8.5));
        srv.tame_pet_mob(w, owner_key(&[7; 16]));
        srv.mobs.iter_mut().find(|m| m.id == w).unwrap().pet.sitting = false;
        // Le maitre s'eloigne a 11 blocs : il le suit.
        srv.clients.get_mut(&1).unwrap().pos = [8.5, 300.0, -2.5];
        // (Arrive a 2 blocs, il peut repartir flaner : on garde le plus pres.)
        let mut d = f64::MAX;
        for _ in 0..80 {
            srv.tick_mobs();
            d = d.min(mob(&srv, w).pos.distance(Vec3::new(8.5, 300.0, -2.5)));
        }
        assert!(d < 5.0, "il a suivi son maitre ({d})");
        // A plus de 12 blocs, il le rejoint d'un bond.
        srv.clients.get_mut(&1).unwrap().pos = [8.5, 300.0, 30.5];
        for _ in 0..12 {
            srv.tick_mobs();
        }
        let d = mob(&srv, w).pos.distance(Vec3::new(8.5, 300.0, 30.5));
        assert!(d < 5.0, "il l'a rejoint d'un bond ({d})");
        // Assis, il reste.
        srv.mobs.iter_mut().find(|m| m.id == w).unwrap().pet.sitting = true;
        let at = mob(&srv, w).pos;
        srv.clients.get_mut(&1).unwrap().pos = [8.5, 300.0, -20.5];
        for _ in 0..40 {
            srv.tick_mobs();
        }
        assert!(mob(&srv, w).pos.distance(at) < 0.5, "assis, il ne suit pas");
    }

    #[test]
    fn a_struck_wild_okami_rallies_its_pack_and_bites() {
        let (mut srv, rx) = meadow();
        let a = spawn(&mut srv, mk::OKAMI, Vec3::new(10.5, 300.0, 8.5));
        let b = spawn(&mut srv, mk::OKAMI, Vec3::new(14.5, 300.0, 8.5));
        let far = spawn(&mut srv, mk::OKAMI, Vec3::new(8.5, 300.0, 40.5));
        srv.attack(1, a);
        assert_eq!(mob(&srv, a).target, Some(1), "frappe, il se fache");
        assert_eq!(mob(&srv, b).target, Some(1), "la meute le suit");
        assert_eq!(mob(&srv, far).target, None, "trop loin pour l'entendre");
        assert!(mob(&srv, a).pet.anger >= 400);
        assert_eq!(mob(&srv, a).panic, 0.0, "l'okami ne fuit pas");
        let hp = srv.clients[&1].hp;
        for _ in 0..60 {
            srv.tick_mobs();
        }
        assert!(srv.clients[&1].hp < hp, "il mord");
        assert!(rx.try_iter().any(|m| matches!(m, ServerMsg::MobState { id, state, .. } if id == a && state & mk::pet::ANGRY != 0)));
    }

    #[test]
    fn okami_hunt_tanuki_and_defend_their_master() {
        let (mut srv, _rx) = meadow();
        spawn(&mut srv, mk::OKAMI, Vec3::new(10.5, 300.0, 8.5));
        let prey = spawn(&mut srv, mk::SHEEP, Vec3::new(16.5, 300.0, 8.5));
        let mut bitten = false;
        for _ in 0..400 {
            srv.tick_mobs();
            if srv.mobs.iter().find(|m| m.id == prey).is_none_or(|m| m.hp < mk::max_hp(mk::SHEEP)) {
                bitten = true;
                break;
            }
        }
        assert!(bitten, "l'okami sauvage chasse le tanuki");
        // Apprivoise, il ne chasse plus le tanuki, mais il defend son maitre.
        let t = spawn(&mut srv, mk::OKAMI, Vec3::new(8.5, 300.0, 12.5));
        srv.tame_pet_mob(t, owner_key(&[7; 16]));
        srv.mobs.iter_mut().find(|m| m.id == t).unwrap().pet.sitting = false;
        let oni = spawn(&mut srv, mk::ZOMBIE, Vec3::new(8.5, 300.0, 4.5));
        srv.pets_rally(1, Foe::Mob(oni));
        assert_eq!(mob(&srv, t).pet.prey, Some(oni), "il attaque qui blesse son maitre");
        // Ni la lanterne hantee, ni un joueur sans combat entre joueurs.
        let lantern = spawn(&mut srv, mk::BOMBYX, Vec3::new(8.5, 300.0, 6.5));
        srv.mobs.iter_mut().find(|m| m.id == t).unwrap().pet.prey = None;
        srv.pets_rally(1, Foe::Mob(lantern));
        assert_eq!(mob(&srv, t).pet.prey, None, "jamais la lanterne hantee");
        let (tx, _rx2) = mpsc::channel();
        let mut other = Client::new(tx, [8.5, 300.0, 14.5]);
        other.ready = true;
        other.account = [9; 16];
        srv.clients.insert(2, other);
        srv.pvp = false;
        srv.pets_rally(1, Foe::Player(2));
        assert_eq!(mob(&srv, t).target, None, "pas de combat entre joueurs");
        srv.pvp = true;
        srv.pets_rally(1, Foe::Player(2));
        assert_eq!(mob(&srv, t).target, Some(2));
    }

    #[test]
    fn skeletons_flee_okami_and_lanterns_flee_neko() {
        let (mut srv, _rx) = meadow();
        srv.clients.get_mut(&1).unwrap().mode = shared::rules::CREATIVE;
        let s = spawn(&mut srv, mk::SKELETON, Vec3::new(8.5, 300.0, 8.5));
        let w = spawn(&mut srv, mk::OKAMI, Vec3::new(11.5, 300.0, 8.5));
        srv.tame_pet_mob(w, owner_key(&[7; 16]));
        for _ in 0..20 {
            srv.tick_mobs();
        }
        assert!(mob(&srv, s).pos.x < 8.0, "le samourai squelette fuit l'okami");
        let l = spawn(&mut srv, mk::BOMBYX, Vec3::new(30.5, 300.0, 8.5));
        let n = spawn(&mut srv, mk::NEKO, Vec3::new(33.5, 300.0, 8.5));
        srv.tame_pet_mob(n, owner_key(&[7; 16]));
        for _ in 0..20 {
            srv.tick_mobs();
        }
        assert!(mob(&srv, l).pos.x < 30.0, "la lanterne hantee fuit le neko");
    }

    #[test]
    fn a_wild_neko_takes_fish_and_brings_a_morning_gift() {
        let (mut srv, _rx) = meadow();
        let n = spawn(&mut srv, mk::NEKO, Vec3::new(10.5, 300.0, 8.5));
        hold(&mut srv, items::RAW_FISH, 64);
        let mut tries = 0;
        while !mob(&srv, n).tame() {
            srv.interact(1, n);
            tries += 1;
            assert!(tries < 60, "un poisson sur trois apprivoise");
        }
        assert!(mob(&srv, n).pet.sitting);
        assert_eq!(mob(&srv, n).max_hp(), 10.0);
        // Le maitre dort a cote : le neko le rejoint et se couche.
        srv.clients.get_mut(&1).unwrap().inv[0] = None;
        srv.interact(1, n);
        assert!(!mob(&srv, n).pet.sitting);
        srv.world.set([8, 300, 9], BED, 0);
        srv.clients.get_mut(&1).unwrap().sleeping = Some(([8, 300, 9], 0));
        srv.clients.get_mut(&1).unwrap().pos = crate::sommeil::bed_spot([8, 300, 9]);
        for _ in 0..80 {
            srv.tick_mobs();
        }
        let m = mob(&srv, n);
        assert!(m.pet.relax && m.pet.on_bed > 16, "il dort contre son maitre");
        assert!(shown_state(m).unwrap() & mk::pet::LYING != 0);
        // Au matin, sept fois sur dix, un cadeau.
        srv.time = 0.0;
        let mut gifts = 0;
        for _ in 0..40 {
            srv.mobs.iter_mut().find(|m| m.id == n).unwrap().pet.relax = true;
            let before = srv.drops.len();
            srv.cat_gifts(1, 200);
            gifts += (srv.drops.len() > before) as u32;
        }
        assert!((18..=38).contains(&gifts), "{gifts} cadeaux sur 40");
        assert!(!mob(&srv, n).pet.relax);
        // Pas de cadeau la nuit.
        srv.time = 0.5;
        srv.mobs.iter_mut().find(|m| m.id == n).unwrap().pet.relax = true;
        let before = srv.drops.len();
        srv.cat_gifts(1, 200);
        assert_eq!(srv.drops.len(), before);
    }

    #[test]
    fn a_wild_neko_flees_and_startles_but_comes_to_still_fish() {
        let (mut srv, _rx) = meadow();
        let n = spawn(&mut srv, mk::NEKO, Vec3::new(14.5, 300.0, 8.5));
        for _ in 0..20 {
            srv.tick_mobs();
        }
        assert!(mob(&srv, n).pos.x > 15.0, "il fuit le joueur");
        // Le poisson cru, immobile : il approche, a 5 blocs.
        srv.mobs.iter_mut().find(|m| m.id == n).unwrap().pos = Vec3::new(13.5, 300.0, 8.5);
        hold(&mut srv, items::RAW_FISH, 1);
        for _ in 0..60 {
            srv.tick_mobs();
        }
        assert!(mob(&srv, n).pos.x < 12.0, "il vient au poisson ({})", mob(&srv, n).pos.x);
        assert!(mob(&srv, n).pet.tempted);
        // Un geste brusque a moins de 6 blocs l'effarouche.
        srv.mobs.iter_mut().find(|m| m.id == n).unwrap().pos = Vec3::new(12.5, 300.0, 8.5);
        srv.tick_mobs();
        srv.clients.get_mut(&1).unwrap().yaw += 0.5;
        srv.tick_mobs();
        assert_eq!(mob(&srv, n).pet.calm, 100, "effarouche");
    }

    #[test]
    fn a_tame_neko_sits_on_a_chest_which_then_stays_shut() {
        let (mut srv, _rx) = meadow();
        let n = spawn(&mut srv, mk::NEKO, Vec3::new(10.5, 300.0, 8.5));
        srv.tame_pet_mob(n, owner_key(&[7; 16]));
        srv.mobs.iter_mut().find(|m| m.id == n).unwrap().pet.sitting = false;
        srv.world.set([12, 300, 8], CHEST, 0);
        let mut sat = false;
        for _ in 0..600 {
            srv.tick_mobs();
            if srv.cat_on_chest([12, 300, 8]) {
                sat = true;
                break;
            }
        }
        let m = mob(&srv, n);
        assert!(sat, "le neko s'assied sur le coffre : {:?} {:?}", m.pos, m.pet.perch);
        assert!(shown_state(mob(&srv, n)).unwrap() & mk::pet::SITTING != 0);
        // Le coffre ne s'ouvre pas sous le neko ; sans lui, si.
        srv.use_item(1, Some(([12, 300, 8], [12, 301, 8])));
        assert!(srv.clients[&1].window == Win::None, "le neko garde le coffre");
        srv.mobs.retain(|m| m.id != n);
        srv.use_item(1, Some(([12, 300, 8], [12, 301, 8])));
        assert!(srv.clients[&1].window == Win::Chest([12, 300, 8]));
    }

    #[test]
    fn tame_pets_breed_tame_babies_and_are_saved() {
        let (mut srv, _rx) = meadow();
        let a = spawn(&mut srv, mk::OKAMI, Vec3::new(10.5, 300.0, 8.5));
        let b = spawn(&mut srv, mk::OKAMI, Vec3::new(11.5, 300.0, 8.5));
        let wild = spawn(&mut srv, mk::OKAMI, Vec3::new(12.5, 300.0, 8.5));
        for id in [a, b] {
            srv.tame_pet_mob(id, owner_key(&[7; 16]));
            srv.mobs.iter_mut().find(|m| m.id == id).unwrap().pet.sitting = false;
            srv.mobs.iter_mut().find(|m| m.id == id).unwrap().pet.variant = 2;
        }
        // Un okami sauvage nourri a l'envie, mais ne s'accouple pas.
        for id in [a, b, wild] {
            hold(&mut srv, items::RAW_MEAT, 1);
            srv.interact(1, id);
            assert!(mob(&srv, id).love > 0.0);
        }
        for _ in 0..5 {
            srv.breed_cycle();
        }
        srv.mettre_bas();
        let babies: Vec<&Mob> = srv.mobs.iter().filter(|m| m.kind == mk::OKAMI && m.age < 0.0).collect();
        assert_eq!(babies.len(), 1, "un seul petit, des deux apprivoises");
        let baby = babies[0];
        assert!(baby.tame(), "le petit est apprivoise");
        assert_eq!(baby.pet.variant, 2);
        assert_eq!(baby.hp, 40.0);
        let saves = srv.mob_saves();
        let s = saves.iter().find(|s| s.kind == mk::OKAMI && s.owner.is_some() && s.age >= 0.0).expect("sauve");
        assert_eq!(s.collar, RED_COLLAR);
        let mut copy = s.clone();
        copy.sitting = true;
        copy.hp = 33.0;
        let id = srv.next_drop;
        srv.restore_mob(copy);
        let m = mob(&srv, id);
        assert!(m.tame() && m.pet.sitting && m.pet.variant == 2);
        assert_eq!(m.hp, 33.0);
    }

    #[test]
    fn wild_neko_wander_off_and_villages_breed_strays() {
        let (mut srv, _rx) = meadow();
        srv.clients.get_mut(&1).unwrap().pos = [8.5, 300.0, -30.5];
        let n = spawn(&mut srv, mk::NEKO, Vec3::new(8.5, 300.0, 45.5));
        let kept = spawn(&mut srv, mk::NEKO, Vec3::new(10.5, 300.0, 45.5));
        srv.tame_pet_mob(kept, owner_key(&[7; 16]));
        for id in [n, kept] {
            srv.mobs.iter_mut().find(|m| m.id == id).unwrap().pet.lived = 2401;
        }
        let mut gone = false;
        for _ in 0..20000 {
            srv.tick_mobs();
            if srv.mobs.iter().all(|m| m.id != n) {
                gone = true;
                break;
            }
        }
        assert!(gone, "le neko errant s'en va");
        assert!(srv.mobs.iter().any(|m| m.id == kept), "le neko apprivoise reste");
        srv.clients.get_mut(&1).unwrap().pos = [8.5, 300.0, 8.5];
        // Un village : un neko errant y nait.
        for k in 0..4 {
            spawn(&mut srv, mk::VILLAGER, Vec3::new(20.5 + k as f64, 300.0, 20.5));
        }
        let mut born = false;
        for t in 0..60 {
            srv.tick = 1200 * t;
            srv.cat_spawner();
            if srv.mobs.iter().filter(|m| m.kind == mk::NEKO).count() > 1 {
                born = true;
                break;
            }
        }
        assert!(born, "un neko errant nait au village");
    }

    /// La couleur du tanuki : la teinture la change (pas tondu, pas la meme couleur ; gardee en creatif), la tonte
    /// et la mort donnent la fourrure de sa couleur, le petit prend le melange de ses parents.
    #[test]
    fn tanuki_take_dyes_and_give_wool_of_their_colour() {
        use shared::dyes;
        let (mut srv, rx) = meadow();
        let t = spawn(&mut srv, mk::SHEEP, Vec3::new(10.5, 300.0, 8.5));
        assert!(mob(&srv, t).pet.variant < 16, "une couleur de naissance");
        srv.mobs.iter_mut().find(|m| m.id == t).unwrap().pet.variant = dyes::WHITE;
        // La teinture rouge : il devient rouge, la teinture est prise.
        hold(&mut srv, dyes::dye(dyes::RED), 2);
        srv.interact(1, t);
        assert_eq!(mob(&srv, t).pet.variant, dyes::RED);
        assert_eq!(srv.clients[&1].inv[0].map(|s| s.n), Some(1));
        // La meme couleur : rien.
        srv.interact(1, t);
        assert_eq!(srv.clients[&1].inv[0].map(|s| s.n), Some(1), "deja rouge, la teinture reste");
        // Les joueurs voient sa couleur.
        srv.tick_mobs();
        assert!(rx.try_iter().any(|m| matches!(m, ServerMsg::MobState { id, state, .. } if id == t && state == dyes::RED as i16)));
        // En creatif, la teinture n'est pas prise.
        srv.clients.get_mut(&1).unwrap().mode = shared::rules::CREATIVE;
        hold(&mut srv, dyes::dye(dyes::BLUE), 1);
        srv.interact(1, t);
        assert_eq!(mob(&srv, t).pet.variant, dyes::BLUE);
        assert_eq!(srv.clients[&1].inv[0].map(|s| s.n), Some(1));
        srv.clients.get_mut(&1).unwrap().mode = shared::rules::SURVIVAL;
        // Tondu : de la fourrure bleue, et plus de teinture.
        hold(&mut srv, items::SHEARS, 1);
        srv.interact(1, t);
        let wool: Vec<_> = srv.drops.iter().map(|d| d.stack).collect();
        assert!(!wool.is_empty() && wool.iter().all(|s| s.id == dyes::wool(dyes::BLUE) as shared::items::Id && (1..=3).contains(&s.n)), "{wool:?}");
        srv.tick_mobs();
        assert!(rx.try_iter().any(|m| matches!(m, ServerMsg::MobState { id, state, .. } if id == t && state == dyes::BLUE as i16 | 16)));
        hold(&mut srv, dyes::dye(dyes::YELLOW), 1);
        srv.interact(1, t);
        assert_eq!(mob(&srv, t).pet.variant, dyes::BLUE, "tondu, il ne prend pas la teinture");
        assert_eq!(srv.clients[&1].inv[0].map(|s| s.n), Some(1));
        // Un autre, vert, meurt : une fourrure verte, une seule.
        srv.drops.clear();
        let g = spawn(&mut srv, mk::SHEEP, Vec3::new(14.5, 300.0, 8.5));
        srv.mobs.iter_mut().find(|m| m.id == g).unwrap().pet.variant = dyes::GREEN;
        srv.mobs.iter_mut().find(|m| m.id == g).unwrap().hp = 0.0;
        srv.tick_mobs();
        let fur: Vec<_> = srv.drops.iter().filter(|d| dyes::wool_color(d.stack.id as B).is_some()).map(|d| d.stack).collect();
        assert_eq!(fur, vec![Stack::new(dyes::wool(dyes::GREEN), 1)]);
        // Le tondu meurt : pas de fourrure.
        srv.drops.clear();
        srv.mobs.iter_mut().find(|m| m.id == t).unwrap().hp = 0.0;
        srv.tick_mobs();
        assert!(srv.drops.iter().all(|d| dyes::wool_color(d.stack.id as B).is_none()));
        // Un rouge et un blanc : un petit rose.
        let a = spawn(&mut srv, mk::SHEEP, Vec3::new(20.5, 300.0, 8.5));
        let b = spawn(&mut srv, mk::SHEEP, Vec3::new(21.5, 300.0, 8.5));
        for (id, c) in [(a, dyes::RED), (b, dyes::WHITE)] {
            let m = srv.mobs.iter_mut().find(|m| m.id == id).unwrap();
            m.pet.variant = c;
            m.love = mk::LOVE_TIME;
        }
        let before: Vec<u32> = srv.mobs.iter().map(|m| m.id).collect();
        for _ in 0..10 {
            srv.breed_cycle();
        }
        srv.mettre_bas();
        let baby = srv.mobs.iter().find(|m| !before.contains(&m.id) && m.kind == mk::SHEEP).expect("un petit");
        assert_eq!(baby.pet.variant, dyes::PINK);
    }

    /// Son maitre teint le collier de l'okami et du neko ; la meme couleur ne fait rien, un autre ne peut pas.
    #[test]
    fn masters_dye_collars() {
        use shared::dyes;
        let (mut srv, _rx) = meadow();
        let w = spawn(&mut srv, mk::OKAMI, Vec3::new(10.5, 300.0, 8.5));
        srv.tame_pet_mob(w, owner_key(&[7; 16]));
        assert_eq!(mob(&srv, w).pet.collar, RED_COLLAR);
        hold(&mut srv, dyes::dye(dyes::BLUE), 2);
        srv.interact(1, w);
        assert_eq!(mob(&srv, w).pet.collar, dyes::BLUE);
        assert!(mob(&srv, w).pet.sitting, "il ne se releve pas");
        assert_eq!(srv.clients[&1].inv[0].map(|s| s.n), Some(1));
        srv.interact(1, w);
        assert_eq!((mob(&srv, w).pet.collar, mob(&srv, w).pet.sitting), (dyes::BLUE, true), "la meme couleur ne fait rien");
        assert_eq!(srv.clients[&1].inv[0].map(|s| s.n), Some(1));
        assert_eq!(mk::pet::collar(shown_state(mob(&srv, w)).unwrap()), dyes::BLUE);
        // Le neko d'un autre : pas touche.
        let n = spawn(&mut srv, mk::NEKO, Vec3::new(8.5, 300.0, 10.5));
        srv.tame_pet_mob(n, owner_key(&[9; 16]));
        hold(&mut srv, dyes::dye(dyes::LIME), 1);
        srv.interact(1, n);
        assert_eq!(mob(&srv, n).pet.collar, RED_COLLAR);
        // Le sien : oui.
        srv.tame_pet_mob(n, owner_key(&[7; 16]));
        srv.interact(1, n);
        assert_eq!(mob(&srv, n).pet.collar, dyes::LIME);
        assert!(srv.clients[&1].inv[0].is_none());
    }

    /// D9n : son maitre lui passe l'armure d'okami ; elle retient les coups et s'use d'autant, une ecaille la
    /// repare de 8, les ciseaux l'otent ; brisee, elle disparait ; elle se garde a l'enregistrement.
    #[test]
    fn the_okami_armor_soaks_mends_and_comes_off() {
        let (mut srv, _rx) = meadow();
        let w = spawn(&mut srv, mk::OKAMI, Vec3::new(10.5, 300.0, 8.5));
        hold(&mut srv, items::OKAMI_YOROI, 1);
        srv.interact(1, w);
        assert!(mob(&srv, w).pet.yoroi.is_none(), "pas sur un okami sauvage");
        srv.tame_pet_mob(w, owner_key(&[7; 16]));
        srv.interact(1, w);
        assert_eq!(mob(&srv, w).pet.yoroi.map(|y| y.dur), Some(64));
        assert!(srv.clients[&1].inv[0].is_none(), "l'armure est passee");
        assert_eq!(mk::pet::armor(shown_state(mob(&srv, w)).unwrap()), 1);
        let hp = mob(&srv, w).hp;
        let m = srv.mobs.iter_mut().find(|m| m.id == w).unwrap();
        assert_eq!(super::super::taken(m, 5.5), 0.0, "le coup est retenu");
        assert_eq!((m.hp, m.pet.yoroi.map(|y| y.dur)), (hp, Some(58)));
        assert_eq!(m.yoroi_event, Some(YOROI_CRACKED), "fendue sous 60");
        assert_eq!(mk::pet::armor(shown_state(m).unwrap()), 2);
        hold(&mut srv, items::SENZANKO_UROKO, 2);
        srv.interact(1, w);
        assert_eq!(mob(&srv, w).pet.yoroi.map(|y| y.dur), Some(64), "reparee, pas au-dela");
        assert_eq!(srv.clients[&1].inv[0].map(|s| s.n), Some(1));
        srv.interact(1, w);
        assert_eq!(srv.clients[&1].inv[0].map(|s| s.n), Some(1), "intacte : l'ecaille ne sert pas");
        // Enregistree, relue.
        let saves = srv.mob_saves();
        let back = saves.iter().find(|s| s.kind == mk::OKAMI).unwrap();
        assert_eq!(back.gear.first().copied().flatten().map(|y| y.id), Some(items::OKAMI_YOROI));
        // Les ciseaux l'otent.
        srv.clients.get_mut(&1).unwrap().inv[0] = Some(Stack::new(items::SHEARS, 1));
        srv.interact(1, w);
        assert!(mob(&srv, w).pet.yoroi.is_none());
        assert!(srv.drops.iter().any(|d| d.stack.id == items::OKAMI_YOROI));
        // Brisee a bout d'usure.
        let m = srv.mobs.iter_mut().find(|m| m.id == w).unwrap();
        m.pet.yoroi = Some(Stack { dur: 3, ..Stack::new(items::OKAMI_YOROI, 1) });
        assert_eq!(super::super::taken(m, 7.0), 0.0, "tout est retenu, meme au-dela");
        assert!(m.pet.yoroi.is_none() && m.yoroi_event == Some(YOROI_BROKEN));
        assert_eq!(super::super::taken(m, 7.0), 7.0);
        let s = Some(Stack::new(items::SENZANKO_UROKO, 1));
        let made = shared::craft::result(&[s, None, None, s, s, s, s, None, s]);
        assert_eq!(made.map(|st| (st.id, st.dur)), Some((items::OKAMI_YOROI, 64)), "six ecailles");
    }
}
