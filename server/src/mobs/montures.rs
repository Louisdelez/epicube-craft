//! Les montures, comme AbstractHorse, Horse, Donkey, Mule, AbstractChestedHorse, Pig et ItemBasedSteering de
//! Minecraft 26.3.
//!
//! L'uma (le cheval), la roba (l'ane) et le raba (le mulet) :
//! - ils naissent dans les plaines, en hardes de 2 a 6 uma (poids 5) ou de 1 a 3 roba (poids 1). Chacun tire sa
//!   vie (15 a 30) ; l'uma tire aussi sa vitesse (0,1125 a 0,3375 bloc par tick) et son saut (0,4 a 1), la roba et
//!   le raba vont a 0,175 et sautent a 0,5 ;
//! - sauvage, il se laisse monter d'une main vide, puis court en tous sens (1,2) ; une fois sur cinquante par tick,
//!   il fait confiance a son cavalier si un tirage sur 100 tombe sous sa confiance, sinon elle monte de 5 et il le
//!   desarconne en se cabrant. Tout objet qui n'est pas un aliment le fache (il se cabre) ;
//! - les aliments soignent, font grandir un petit et donnent confiance : riz (2 PV, 20 s, +3), kuromitsu (1, 30 s,
//!   +3), pomme et daikon (3, 60 s, +3), daikon dore (4, 60 s, +5 ; il met en amour un equide apprivoise adulte).
//!   Chez un equide apprivoise, la confiance ne monte que si l'aliment a servi a autre chose ;
//! - apprivoise : Maj + clic droit ouvre son harnachement (la touche d'inventaire aussi, en selle) ; la selle se
//!   pose d'un clic, le bajo aussi (l'uma seul : cuir 3, fer 5, or 7, diamant 11, tamahagane 19 points
//!   d'armure), la malle aussi (roba, raba : quinze cases) ; les cisailles otent le bajo, puis la selle ;
//! - selle, il se mene : en avant a la vitesse de son attribut (de cote a moitie, en arriere au quart), tourne
//!   comme son cavalier ; le saut se prepare en tenant la touche (pleine force a 10 ticks, puis 0,8) et part a sa
//!   force de saut fois la preparation, avec un elan de 0,4 x la preparation en avant ; il gravit un bloc sans
//!   sauter ; il tombe sans mal jusqu'a 6 blocs (la moitie des degats au-dela) et son cavalier encaisse la chute
//!   comme s'il tombait lui-meme ;
//! - il broute (1 chance sur 300 par tick, 50 ticks sans bouger), se soigne d'un point une fois sur 900, se cabre
//!   une fois sur trois quand on le frappe ;
//! - deux equides apprivoises, adultes, en pleine sante, sans cavalier et en amour s'accouplent : uma et uma
//!   donnent un uma, roba et roba une roba, uma et roba un raba ; le petit prend chaque qualite autour de la
//!   moyenne de ses parents (voir `offspring_stat`), l'uma la robe d'un parent (4 fois sur 9 chacun, sinon au
//!   hasard) et ses marques de meme (2 fois sur 5) ; le raba est sterile ;
//! - a sa mort, il laisse 0 a 2 cuirs, sa selle, son bajo, sa malle et ce qu'elle contient.
//!
//! Le sanglier (le cochon) :
//! - une selle se pose d'un clic sur un adulte ; selle, il se monte d'une main vide ; accroupi, les cisailles la
//!   reprennent ;
//! - son cavalier le mene en tenant le daikon au bout d'un baton : il va droit la ou regarde son cavalier, a
//!   0,25 x 0,225 bloc par tick ; un clic droit du baton l'emballe de 140 a 980 ticks (sa vitesse enfle jusqu'a
//!   2,15 fois, puis retombe) et use le baton de 7 crans (use jusqu'au bout, il redevient une canne).
use super::*;
use compagnons::owner_key;
use shared::physics::STEP;

/// Les cases du harnachement d'une monture (`World::cargo`) : la selle, le bajo, puis la malle.
pub(crate) const SADDLE_SLOT: usize = 0;
pub(crate) const ARMOR_SLOT: usize = 1;
pub(crate) const PACK_SLOTS: usize = 15;
/// La confiance la plus haute (getMaxTemper).
pub(crate) const MAX_TEMPER: i32 = 100;

/// Ce qui fait d'une creature une monture.
#[derive(Clone, Debug, Default)]
pub(crate) struct Steed {
    /// Confiance de l'equide sauvage (0 a 100).
    pub temper: i32,
    /// Qualites : vie maximum, vitesse (blocs par tick), force de saut.
    pub stats: [f64; 3],
    /// La roba ou le raba porte sa malle.
    pub chest: bool,
    /// Ticks pendant lesquels il reste cabre ; cabre pour sauter, il garde son elan (allowStandSliding).
    pub rear: i32,
    pub slide: bool,
    /// Ticks passes a brouter (0 : il ne broute pas).
    pub eat: i32,
    /// Le saut demande par le cavalier (playerJumpPendingScale), qui part du sol.
    pub jump: f64,
    /// Sanglier emballe par le baton : (ticks ecoules, duree).
    pub boost: Option<(i32, i32)>,
    /// Equide sauvage monte : ou il court.
    pub crazy: Option<Vec3>,
    /// Hauteur de chute en cours, quand il est mene.
    pub fall: f64,
    /// L'etat deja montre aux joueurs.
    pub shown: i16,
}

/// Le cavalier d'une monture, vu au debut du tick.
pub(crate) struct Rider {
    pub id: u32,
    pub key: String,
    pub yaw: f64,
    pub keys: u8,
    /// Il tient le daikon au bout d'un baton (dans l'une ou l'autre main).
    pub stick: bool,
}

/// Ce que fait une monture ce tick.
pub(crate) enum Lead {
    /// Sa vie animale ordinaire.
    Free,
    /// Cabree ou qui broute : elle ne bouge pas.
    Still,
    /// Sauvage et montee : elle court vers ce but.
    Crazy(Vec3),
    /// Menee par son cavalier.
    Reins { yaw: f64, keys: u8 },
}

/// Le nombre de cases du harnachement : une pour le sanglier (la selle), deux pour un equide, quinze de plus pour
/// la malle.
pub(crate) fn gear_slots(kind: u8, chest: bool) -> usize {
    match kind {
        mk::PIG => 1,
        k if mk::chested(k) && chest => 2 + PACK_SLOTS,
        k if mk::equine(k) => 2,
        _ => 0,
    }
}

/// La monture porte sa selle.
pub(crate) fn saddled(world: &World, id: u32) -> bool {
    world.cargo.get(&id).and_then(|s| s.get(SADDLE_SLOT)).is_some_and(|s| s.is_some_and(|st| st.id == items::SADDLE))
}

/// La matiere du bajo porte (0 : aucun).
pub(crate) fn armor_tier(world: &World, id: u32) -> u8 {
    world.cargo.get(&id).and_then(|s| s.get(ARMOR_SLOT)).copied().flatten().and_then(|st| items::bajo(st.id)).unwrap_or(0)
}

/// L'armure d'une creature (points, robustesse) : celle de son espece, plus le bajo d'un uma.
pub(crate) fn defense(world: &World, m: &Mob) -> (f64, f64) {
    let (a, t, _) = if m.kind == mk::UMA { items::bajo_defense(armor_tier(world, m.id)) } else { (0.0, 0.0, 0.0) };
    (mk::armor(m.kind) + a, t)
}

/// Ce qu'accepte une case du harnachement : la selle en 0, un bajo en 1 (sur un uma), tout dans la malle.
pub(crate) fn gear_accepts(kind: u8, slot: usize, id: u16) -> bool {
    match slot {
        SADDLE_SLOT => id == items::SADDLE,
        ARMOR_SLOT => kind == mk::UMA && items::bajo(id).is_some(),
        _ => mk::chested(kind),
    }
}

/// La qualite d'un petit (AbstractHorse.createOffspringAttribute) : la moyenne des parents, plus ou moins leur
/// ecart et 15 % de l'etendue de part et d'autre, fois un tirage (la moyenne de trois, moins 0,5) ; ce qui deborde
/// des bornes s'y replie.
pub(crate) fn offspring_stat(a: f64, b: f64, lo: f64, hi: f64, rolls: [f64; 3]) -> f64 {
    let (a, b) = (a.clamp(lo, hi), b.clamp(lo, hi));
    let margin = 0.15 * (hi - lo);
    let range = (a - b).abs() + margin * 2.0;
    let quality = (rolls[0] + rolls[1] + rolls[2]) / 3.0 - 0.5;
    let v = (a + b) / 2.0 + range * quality;
    if v > hi {
        hi - (v - hi)
    } else if v < lo {
        lo + (lo - v)
    } else {
        v
    }
}

/// Ce que rapporte un aliment a un equide (handleEating) : (soin, secondes de croissance, confiance, amour).
fn ration(id: u16) -> (f64, f64, i32, bool) {
    match id {
        items::WHEAT_ITEM => (2.0, 20.0, 3, false),
        items::KUROMITSU => (1.0, 30.0, 3, false),
        items::APPLE | items::CARROT_ITEM => (3.0, 60.0, 3, false),
        items::GOLDEN_DAIKON => (4.0, 60.0, 5, true),
        _ => (0.0, 0.0, 0, false),
    }
}

/// L'elan du sanglier emballe (ItemBasedSteering.boostFactor) : 1 + 1,15 x sin(pi x avancement).
fn boost_factor(boost: Option<(i32, i32)>) -> f64 {
    boost.map_or(1.0, |(t, total)| 1.0 + 1.15 * (t as f64 / total.max(1) as f64 * std::f64::consts::PI).sin())
}

/// L'etat visible d'une monture (voir `shared::mobs::steed`) ; le sanglier ne montre que sa selle.
pub(crate) fn shown_state(m: &Mob, world: &World) -> Option<i16> {
    use mk::steed::*;
    if !mk::equine(m.kind) && m.kind != mk::PIG {
        return None;
    }
    let s = &m.steed;
    let mut flags = 0;
    if m.pet.owner.is_some() {
        flags |= TAME;
    }
    if saddled(world, m.id) {
        flags |= SADDLE;
    }
    if s.chest {
        flags |= CHEST;
    }
    if s.rear > 0 {
        flags |= REAR;
    }
    if s.eat > 0 {
        flags |= EAT;
    }
    Some(pack(flags, armor_tier(world, m.id), m.pet.variant & 15, m.pet.variant >> 4))
}

/// L'etat visible d'une monture, s'il a change depuis le dernier envoi.
pub(crate) fn state_change(m: &mut Mob, world: &World) -> Option<i16> {
    let s = shown_state(m, world)?;
    (s != m.steed.shown).then(|| {
        m.steed.shown = s;
        s
    })
}

/// Un tick de monture menee par son cavalier, en blocs par tick (LivingEntity.travel avec les entrees de
/// AbstractHorse.getRiddenInput ou de Pig) : l'elan s'ajoute dans l'axe du cavalier (au sol, la vitesse fois
/// 0,216 / glissance au cube ; en l'air, le dixieme de la vitesse ; dans l'eau 0,02), puis la pesanteur (0,08,
/// freinee de 2 %) et le frein du sol (glissance x 0,91 ; 0,91 en l'air ; 0,8 dans l'eau). Renvoie (au sol, mur
/// heurte, chute encaissee a l'atterrissage).
pub(crate) fn ridden_step(world: &World, m: &mut Mob, yaw: f64, keys: u8, wet: bool) -> (bool, bool, Option<f64>) {
    use shared::proto::steer::*;
    let pig = m.kind == mk::PIG;
    let (hw, h) = mk::size(m.kind);
    m.yaw = yaw;
    let axis = |a: u8, b: u8| (keys & a != 0) as i32 as f64 - (keys & b != 0) as i32 as f64;
    let (mut strafe, mut fwd) = if pig { (0.0, 1.0) } else { (axis(LEFT, RIGHT) * 0.5, axis(FORWARD, BACK)) };
    if fwd <= 0.0 {
        fwd *= 0.25;
    }
    let on_ground = m.on_ground;
    let s = &mut m.steed;
    // Cabre sans avoir saute (fache), il ne bouge plus.
    if on_ground && s.jump == 0.0 && s.rear > 0 && !s.slide {
        (strafe, fwd) = (0.0, 0.0);
    }
    let speed = if pig { 0.25 * 0.225 * boost_factor(s.boost) } else { s.stats[1] };
    let mut v = m.vel * DT;
    let (sn, cs) = yaw.sin_cos();
    // Le saut prepare part du sol (executeRidersJump).
    if on_ground {
        if s.jump > 0.0 && !pig && !wet {
            v.y = s.stats[2] * s.jump;
            if fwd > 0.0 {
                v.x += sn * 0.4 * s.jump;
                v.z += cs * 0.4 * s.jump;
            }
        }
        s.jump = 0.0;
    }
    let under = world.get(cell(m.pos - Vec3::Y * 0.5)).map_or(AIR, |x| x.0);
    let f = crate::bateau::friction(under);
    let accel = if wet {
        0.02
    } else if on_ground {
        speed * 0.216 / (f * f * f)
    } else {
        speed * 0.1
    };
    let mut input = Vec3::new(strafe, 0.0, fwd);
    let len = input.length();
    if len > 1e-7 {
        if len > 1.0 {
            input /= len;
        }
        input *= accel;
        // En avant : (sin, cos) ; a gauche : (cos, -sin).
        v.x += input.z * sn + input.x * cs;
        v.z += input.z * cs - input.x * sn;
    }
    let y0 = m.pos.y;
    let mut vel = v / DT;
    let r = move_body(world, &mut m.pos, &mut vel, hw, h, if pig { STEP } else { 1.0 }, DT);
    let mut v = vel * DT;
    if wet {
        v.x *= 0.8;
        v.z *= 0.8;
        v.y = (v.y + 0.035).min(0.1);
    } else {
        v.y = (v.y - 0.08) * 0.98;
        let drag = if on_ground { f * 0.91 } else { 0.91 };
        v.x *= drag;
        v.z *= drag;
    }
    // Le sanglier mene gravit un bloc d'un saut quand il bute.
    if pig && r.on_ground && r.hit_wall && !wet {
        v.y = 0.42;
    }
    m.on_ground = r.on_ground;
    m.vel = v / DT;
    let s = &mut m.steed;
    let dy = m.pos.y - y0;
    let mut landed = None;
    if wet {
        s.fall = 0.0;
    } else if r.on_ground {
        if s.fall > 0.0 {
            landed = Some(s.fall);
        }
        s.fall = 0.0;
    } else if dy < 0.0 {
        s.fall -= dy;
    }
    (r.on_ground, r.hit_wall, landed)
}

/// Les degats d'une chute pour une monture : l'equide tombe sans mal jusqu'a 6 blocs et n'encaisse que la moitie
/// au-dela (calculateFallDamage) ; le sanglier, des 3 blocs.
pub(crate) fn fall_damage(kind: u8, fall: f64) -> f64 {
    let (safe, k) = if mk::equine(kind) { (6.0, 0.5) } else { (3.0, 1.0) };
    ((fall + 1e-6 - safe) * k).floor().max(0.0)
}

impl Server {
    /// Les cavaliers des montures (leur premier passager, un joueur), au debut du tick des creatures.
    pub(crate) fn steed_riders(&self) -> HashMap<u32, Rider> {
        self.mobs
            .iter()
            .filter(|m| (mk::equine(m.kind) || m.kind == mk::PIG) && m.hp > 0.0)
            .filter_map(|m| match m.ride.seats.first() {
                Some(crate::bateau::Seat::Player(p)) => self.clients.get(p).filter(|c| c.ready && !c.dead && c.dim == self.dim && c.riding == Some(m.id)).map(|c| {
                    let stick = c.held() == Some(items::DAIKON_STICK) || c.offhand.is_some_and(|st| st.id == items::DAIKON_STICK);
                    (m.id, Rider { id: *p, key: owner_key(&c.account), yaw: c.yaw, keys: c.steer, stick })
                }),
                _ => None,
            })
            .collect()
    }

    /// Les qualites et la robe d'un equide qui nait (une harde partage sa robe : voir `naissance`).
    pub(crate) fn steed_birth(&mut self, kind: u8) -> (Steed, u8) {
        if !mk::equine(kind) {
            return (Steed::default(), 0);
        }
        let stats = mk::steed_stats(kind, || self.rng.d());
        let variant = if kind == mk::UMA { self.rng.range(0, mk::ROBES as i32) as u8 | (self.rng.range(0, mk::MARKINGS as i32) as u8) << 4 } else { 0 };
        (Steed { stats, ..Default::default() }, variant)
    }

    /// Une harde d'uma partage sa robe (HorseGroupData) : la premiere nee donne la sienne aux suivantes.
    pub(crate) fn herd_robe(&mut self, id: u32, robe: &mut Option<u8>) {
        let Some(m) = self.mobs.iter_mut().find(|m| m.id == id && m.kind == mk::UMA) else { return };
        match *robe {
            Some(r) => m.pet.variant = (m.pet.variant & !15) | r,
            None => *robe = Some(m.pet.variant & 15),
        }
    }

    /// Un tick de monture, avant ses buts ordinaires : cabrage, broutage, soin, elan du sanglier ; l'equide sauvage
    /// monte court en tous sens et finit par faire confiance ou desarconner ; le cavalier qui tient les renes.
    pub(super) fn steed_step(&mut self, m: &mut Mob, rider: Option<&Rider>, speed: f64, acts: &mut Vec<Act>) -> Lead {
        let equine = mk::equine(m.kind);
        let s = &mut m.steed;
        s.rear = (s.rear - 1).max(0);
        if s.rear == 0 {
            s.slide = false;
        }
        if equine && self.rng.range(0, 900) == 0 && m.hp < m.max_hp() {
            m.hp = (m.hp + 1.0).min(m.max_hp());
        }
        let saddle = saddled(&self.world, m.id);
        let tame = m.pet.owner.is_some();
        let controlled = rider.is_some_and(|r| if equine { tame && saddle } else { saddle && r.stick });
        // Il broute (une chance sur 300 par tick, sur l'herbe, sans cavalier), 50 ticks durant.
        let s = &mut m.steed;
        if equine && s.eat == 0 && rider.is_none() && self.rng.range(0, 300) == 0 && self.world.get(cell(m.pos - Vec3::Y * 0.5)).is_some_and(|x| x.0 == GRASS) {
            s.eat = 1;
        }
        if s.eat > 0 {
            s.eat += 1;
            if s.eat > 50 || rider.is_some() {
                s.eat = 0;
            }
        }
        if controlled {
            let r = rider.expect("cavalier");
            if let Some((t, total)) = s.boost {
                s.boost = (t + 1 <= total).then_some((t + 1, total));
            }
            s.crazy = None;
            return Lead::Reins { yaw: r.yaw, keys: r.keys };
        }
        s.boost = None;
        if let (Some(r), true, false) = (rider, equine, tame) {
            // RunAroundLikeCrazyGoal : il file vers un point a 5 blocs, a 1,2.
            if s.crazy.is_none_or(|to| Vec3::new(to.x - m.pos.x, 0.0, to.z - m.pos.z).length() < 1.0) {
                let a = self.rng.d() * std::f64::consts::TAU;
                let d = 1.0 + self.rng.d() * 4.0;
                s.crazy = Some(m.pos + Vec3::new(a.sin() * d, 0.0, a.cos() * d));
            }
            let to = s.crazy.unwrap_or(m.pos);
            let want = Vec3::new(to.x - m.pos.x, 0.0, to.z - m.pos.z).normalize_or_zero() * speed * 1.2;
            if self.rng.range(0, 50) == 0 {
                if s.temper > 0 && self.rng.range(0, MAX_TEMPER) < s.temper {
                    // Il fait confiance a son cavalier.
                    m.pet.owner = Some(r.key.clone());
                    s.crazy = None;
                    let text = match m.kind {
                        mk::UMA => "L'uma vous fait confiance",
                        mk::ROBA => "La roba vous fait confiance",
                        _ => "Le raba vous fait confiance",
                    };
                    self.info(r.id, text);
                    return Lead::Free;
                }
                s.temper = (s.temper + 5).min(MAX_TEMPER);
                s.crazy = None;
                s.rear = 20;
                acts.push(Act::Eject(m.id));
                return Lead::Still;
            }
            return Lead::Crazy(want);
        }
        s.crazy = None;
        if s.eat > 0 || s.rear > 0 {
            Lead::Still
        } else {
            Lead::Free
        }
    }

    /// Clic droit sur un equide ou un sanglier (AbstractHorse.mobInteract, Horse, AbstractChestedHorse, Pig).
    /// Vrai si c'est traite ici ; sinon la vie animale commune s'en charge (le sanglier qu'on nourrit).
    pub(crate) fn steed_interact(&mut self, id: u32, mob_id: u32) -> bool {
        let Some(c) = self.clients.get(&id) else { return false };
        let Some(m) = self.mobs.iter().find(|m| m.id == mob_id && (mk::equine(m.kind) || m.kind == mk::PIG) && m.hp > 0.0) else { return false };
        // En selle, le meme geste fait descendre.
        if c.riding == Some(mob_id) {
            self.set_ride(id, None);
            return true;
        }
        if c.dead || c.eye().distance(m.pos) > 6.0 {
            return true;
        }
        let (item, sneaking) = (c.held(), c.sneaking);
        let (kind, baby, tame, ridden, chest) = (m.kind, m.age < 0.0, m.pet.owner.is_some(), !m.ride.seats.is_empty(), m.steed.chest);
        let saddle = saddled(&self.world, mob_id);
        let armored = armor_tier(&self.world, mob_id) > 0;
        let food = item.is_some_and(|h| mk::food(kind, h));
        if kind == mk::PIG {
            // Selle, et sans aliment ni Maj : on le monte. Accroupi, les cisailles reprennent la selle.
            if !food && saddle && !ridden && !sneaking {
                self.mount(id, mob_id);
                return true;
            }
            if item == Some(items::SADDLE) && !saddle && !baby {
                self.put_gear(id, mob_id, SADDLE_SLOT);
                return true;
            }
            if item == Some(items::SHEARS) && saddle && !ridden {
                self.shear_gear(id, mob_id);
                return true;
            }
            return false;
        }
        if ridden {
            return true;
        }
        if tame && sneaking && !baby {
            self.open_steed(id, mob_id);
            return true;
        }
        if let Some(h) = item {
            if food {
                self.feed_steed(id, mob_id, h);
                return true;
            }
            if !tame {
                self.make_mad(mob_id);
                return true;
            }
            if !baby {
                if mk::chested(kind) && h == CHEST as u16 && !chest {
                    self.put_chest(id, mob_id);
                    return true;
                }
                if h == items::SHEARS && (armored || saddle) {
                    self.shear_gear(id, mob_id);
                    return true;
                }
                if h == items::SADDLE && !saddle {
                    self.put_gear(id, mob_id, SADDLE_SLOT);
                    return true;
                }
                if kind == mk::UMA && items::bajo(h).is_some() && !armored {
                    self.put_gear(id, mob_id, ARMOR_SLOT);
                    return true;
                }
            }
        }
        if !baby {
            self.mount(id, mob_id);
        }
        true
    }

    /// Le joueur monte en selle, s'il reste la place : la monture cesse de brouter et de se cabrer.
    fn mount(&mut self, id: u32, v: u32) {
        let Some(m) = self.mobs.iter_mut().find(|m| m.id == v) else { return };
        if !crate::bateau::room(m) {
            return;
        }
        m.steed.eat = 0;
        m.steed.rear = 0;
        m.panic = 0.0;
        self.set_ride(id, Some(v));
    }

    /// Fache : il se cabre 20 ticks (makeMad).
    fn make_mad(&mut self, v: u32) {
        if let Some(m) = self.mobs.iter_mut().find(|m| m.id == v) {
            if m.steed.rear == 0 {
                m.steed.rear = 20;
                m.steed.eat = 0;
            }
        }
    }

    /// Prend un objet de la main du joueur (sauf en creatif).
    fn take_one(&mut self, id: u32) -> Option<Stack> {
        let c = self.clients.get_mut(&id)?;
        let st = c.inv[c.sel]?;
        if c.mode != shared::rules::CREATIVE {
            c.inv[c.sel] = (st.n > 1).then_some(Stack { n: st.n - 1, ..st });
            c.inv_dirty = true;
        }
        Some(Stack { n: 1, ..st })
    }

    /// Le harnachement d'une monture, a sa taille (la malle l'agrandit).
    fn gear_mut(&mut self, v: u32) -> Option<&mut Vec<Slot>> {
        let m = self.mobs.iter().find(|m| m.id == v)?;
        let n = gear_slots(m.kind, m.steed.chest);
        let gear = self.world.cargo.entry(v).or_insert_with(Vec::new);
        gear.resize(n, None);
        Some(gear)
    }

    /// La selle ou le bajo tenus en main se posent sur la monture.
    fn put_gear(&mut self, id: u32, v: u32, slot: usize) {
        let Some(st) = self.take_one(id) else { return };
        let Some(gear) = self.gear_mut(v) else { return };
        if let Some(s) = gear.get_mut(slot) {
            *s = Some(st);
        }
        self.cont_dirty.insert(crate::wagons::cargo_key(v));
        if let Some(m) = self.mobs.iter().find(|m| m.id == v) {
            self.sound(cell(m.pos), shared::proto::sound::LEVER, 0);
        }
    }

    /// La malle se fixe sur la roba ou le raba : quinze cases de plus.
    fn put_chest(&mut self, id: u32, v: u32) {
        if self.take_one(id).is_none() {
            return;
        }
        let Some(m) = self.mobs.iter_mut().find(|m| m.id == v) else { return };
        m.steed.chest = true;
        let at = cell(m.pos);
        self.gear_mut(v);
        self.sound(at, shared::proto::sound::CHEST_CLOSE, 0);
    }

    /// Les cisailles otent le bajo, sinon la selle (Mob.attemptToShearEquipment), qui tombe a terre ; elles s'usent
    /// d'un cran.
    fn shear_gear(&mut self, id: u32, v: u32) {
        let Some(m) = self.mobs.iter().find(|m| m.id == v) else { return };
        let at = m.pos + Vec3::Y * mk::seat_offset(m.kind, 0.0, 0, 1, true, false)[1].max(0.5);
        let Some(gear) = self.gear_mut(v) else { return };
        let taken = if gear.get(ARMOR_SLOT).is_some_and(|s| s.is_some()) { gear[ARMOR_SLOT].take() } else { gear.get_mut(SADDLE_SLOT).and_then(|s| s.take()) };
        let Some(st) = taken else { return };
        self.cont_dirty.insert(crate::wagons::cargo_key(v));
        self.spawn_drop(at, Vec3::Y * 2.0, st, 0.5);
        self.sound(cell(at), shared::proto::sound::BUTTON, 0);
        self.wear_held(id);
    }

    /// Un aliment donne a un equide (handleEating) : soin, croissance, amour, confiance, chacun s'il sert.
    fn feed_steed(&mut self, id: u32, v: u32, item: u16) {
        let (heal, grow, temper, love) = ration(item);
        let Some(m) = self.mobs.iter_mut().find(|m| m.id == v) else { return };
        let tame = m.pet.owner.is_some();
        let max = m.max_hp();
        let mut used = false;
        let mut said = None;
        if love && tame && m.age >= 0.0 && m.breed_cd <= 0.0 && m.love <= 0.0 {
            m.love = mk::LOVE_TIME;
            said = Some("L'animal est pret a se reproduire");
            used = true;
        }
        if m.hp < max && heal > 0.0 {
            m.hp = (m.hp + heal).min(max);
            used = true;
        }
        let mut grown = None;
        if m.age < 0.0 && grow > 0.0 {
            m.age = (m.age + grow).min(0.0);
            if m.age >= 0.0 {
                grown = Some(Self::mob_msg(m));
            }
            used = true;
        }
        if temper > 0 && (used || !tame) && m.steed.temper < MAX_TEMPER {
            m.steed.temper = (m.steed.temper + temper).min(MAX_TEMPER);
            used = true;
        }
        if !used {
            return;
        }
        self.take_one(id);
        if let Some(msg) = grown {
            self.broadcast(msg, None);
        }
        if let Some(text) = said {
            self.info(id, text);
        }
    }

    /// Ouvre le harnachement d'une monture apprivoisee : selle et bajo pour l'uma, selle et malle pour la roba et
    /// le raba.
    pub(crate) fn open_steed(&mut self, id: u32, v: u32) {
        if self.gear_mut(v).is_none() {
            return;
        }
        self.open_window(id, Win::Mount(v));
    }

    /// La monture apprivoisee du joueur, s'il est en selle (la touche d'inventaire ouvre alors son harnachement).
    pub(crate) fn ridden_steed(&self, id: u32) -> Option<u32> {
        let v = self.clients.get(&id)?.riding?;
        self.mobs.iter().find(|m| m.id == v && mk::equine(m.kind) && m.pet.owner.is_some()).map(|m| m.id)
    }

    /// Le cavalier lache la touche de saut (AbstractHorse.onPlayerJump, handleStartJump) : un equide selle et
    /// apprivoise saute des qu'il touche le sol, d'autant plus haut que le saut a ete prepare (0,4 + 0,4 x
    /// preparation / 90, pleine force a 90), et se cabre en partant.
    pub(crate) fn ride_jump(&mut self, id: u32, power: u8) {
        let Some(v) = self.clients.get(&id).and_then(|c| c.riding) else { return };
        let saddle = saddled(&self.world, v);
        let Some(m) = self.mobs.iter_mut().find(|m| m.id == v && mk::equine(m.kind)) else { return };
        let driver = matches!(m.ride.seats.first(), Some(crate::bateau::Seat::Player(p)) if *p == id);
        if !saddle || m.pet.owner.is_none() || !driver {
            return;
        }
        let power = power.min(100) as f64;
        m.steed.jump = if power >= 90.0 { 1.0 } else { 0.4 + 0.4 * power / 90.0 };
        if power > 0.0 {
            m.steed.slide = true;
            m.steed.rear = 20;
            m.steed.eat = 0;
        }
    }

    /// Clic droit du daikon au bout d'un baton en menant un sanglier selle : il s'emballe 140 a 980 ticks, s'il ne
    /// l'est deja, et le baton s'use de 7 crans (use jusqu'au bout, il redevient une canne). Vrai s'il s'emballe.
    pub(crate) fn stick_boost(&mut self, id: u32) -> bool {
        let Some(v) = self.clients.get(&id).and_then(|c| c.riding) else { return false };
        if !saddled(&self.world, v) {
            return false;
        }
        let total = self.rng.range(140, 981);
        let Some(m) = self.mobs.iter_mut().find(|m| m.id == v && m.kind == mk::PIG) else { return false };
        let driver = matches!(m.ride.seats.first(), Some(crate::bateau::Seat::Player(p)) if *p == id);
        if !driver || m.steed.boost.is_some() {
            return false;
        }
        m.steed.boost = Some((0, total));
        let rolls: [f64; 7] = std::array::from_fn(|_| self.rng.d());
        let Some(c) = self.clients.get_mut(&id) else { return true };
        if c.mode != shared::rules::CREATIVE {
            if let Some(st) = c.inv[c.sel].as_mut().filter(|st| st.id == items::DAIKON_STICK) {
                // Chaque cran d'usure n'est encaisse qu'une fois sur (Solidite + 1).
                let keep = 1.0 / (st.ench.level(shared::ench::UNBREAKING) as f64 + 1.0);
                let worn = rolls.iter().filter(|r| **r < keep).count() as u16;
                let left = st.dur.saturating_sub(worn);
                if left == 0 {
                    c.inv[c.sel] = Some(Stack { dur: items::max_dur(items::FISHING_ROD), ..Stack::new(items::FISHING_ROD, 1) });
                } else {
                    st.dur = left;
                }
                c.inv_dirty = true;
            }
        }
        true
    }

    /// Ce que le cavalier d'une monture vivante voit de sa vie (la barre qui remplace la faim), quand elle change.
    pub(crate) fn steed_hud(&mut self) {
        let mut out = Vec::new();
        for (id, c) in self.clients.iter() {
            let hp = c.riding.and_then(|v| self.mobs.iter().find(|m| m.id == v && (mk::equine(m.kind) || m.kind == mk::PIG))).map(|m| [m.hp.max(0.0) as f32, m.max_hp() as f32]);
            if hp != c.steed_hp {
                out.push((*id, hp));
            }
        }
        for (id, hp) in out {
            if let Some(c) = self.clients.get_mut(&id) {
                c.steed_hp = hp;
                c.send(ServerMsg::Steed { hp });
            }
        }
    }

    /// Le petit de deux equides : son espece, ses qualites, sa robe.
    pub(crate) fn foal(&mut self, a: usize, b: usize) -> (u8, Steed, u8) {
        let (ka, kb) = (self.mobs[a].kind, self.mobs[b].kind);
        let kind = mk::offspring(ka, kb);
        let (sa, sb) = (self.mobs[a].steed.stats, self.mobs[b].steed.stats);
        let mut stats = [0.0; 3];
        for (k, stat) in stats.iter_mut().enumerate() {
            let rolls = [self.rng.d(), self.rng.d(), self.rng.d()];
            *stat = offspring_stat(sa[k], sb[k], mk::STEED_MIN[k], mk::STEED_MAX[k], rolls);
        }
        let variant = if kind == mk::UMA && ka == mk::UMA && kb == mk::UMA {
            let (va, vb) = (self.mobs[a].pet.variant, self.mobs[b].pet.variant);
            let robe = match self.rng.range(0, 9) {
                0..=3 => va & 15,
                4..=7 => vb & 15,
                _ => self.rng.range(0, mk::ROBES as i32) as u8,
            };
            let marks = match self.rng.range(0, 5) {
                0 | 1 => va >> 4,
                2 | 3 => vb >> 4,
                _ => self.rng.range(0, mk::MARKINGS as i32) as u8,
            };
            robe | marks << 4
        } else {
            0
        };
        (kind, Steed { stats, ..Default::default() }, variant)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;

    /// Une prairie d'herbe a perte de vue, un joueur au milieu.
    fn meadow() -> (Server, mpsc::Receiver<ServerMsg>) {
        let mut srv = Server::new(7, None);
        for dz in -3..=3 {
            for dx in -3..=3 {
                srv.world.ensure((dx, dz));
            }
        }
        for z in -40..40 {
            for x in -40..40 {
                srv.world.set([x, 299, z], GRASS, 0);
                for y in 300..306 {
                    srv.world.set([x, y, z], AIR, 0);
                }
            }
        }
        srv.world.updates.clear();
        srv.spawning = false;
        let (tx, rx) = mpsc::channel();
        let mut c = Client::new(tx, [0.5, 300.0, 0.5]);
        c.ready = true;
        srv.clients.insert(1, c);
        (srv, rx)
    }

    fn uma(srv: &mut Server, at: Vec3) -> u32 {
        let id = srv.next_drop;
        srv.spawn_mob(mk::UMA, at, 0.0, mk::max_hp(mk::UMA));
        id
    }

    fn hold(srv: &mut Server, item: u16, n: u8) {
        let c = srv.clients.get_mut(&1).unwrap();
        c.inv[c.sel] = Some(Stack { dur: items::max_dur(item), ..Stack::new(item, n) });
    }

    fn mob(srv: &Server, id: u32) -> &Mob {
        srv.mobs.iter().find(|m| m.id == id).expect("monture")
    }

    fn run(srv: &mut Server, ticks: usize) {
        for _ in 0..ticks {
            srv.tick_mobs();
            srv.tick_seats();
            srv.steed_hud();
        }
    }

    #[test]
    fn stats_follow_minecraft_bounds() {
        let mut rng = Rng::new(3);
        for _ in 0..2000 {
            let s = mk::steed_stats(mk::UMA, || rng.d());
            assert!((15.0..=30.0).contains(&s[0]) && s[0].fract() == 0.0);
            assert!((0.1125..=0.3375).contains(&s[1]));
            assert!((0.4..=1.0).contains(&s[2]));
            let d = mk::steed_stats(mk::ROBA, || rng.d());
            assert_eq!((d[1], d[2]), (0.175, 0.5));
        }
        // Les petits : autour de la moyenne, repliés dans les bornes.
        assert!((offspring_stat(0.2, 0.2, 0.1125, 0.3375, [0.5; 3]) - 0.2).abs() < 1e-9);
        let top = offspring_stat(0.3375, 0.3375, 0.1125, 0.3375, [1.0; 3]);
        assert!(top <= 0.3375 && top > 0.3);
        assert_eq!(fall_damage(mk::UMA, 6.0), 0.0);
        assert_eq!(fall_damage(mk::UMA, 10.0), 2.0);
        assert_eq!(fall_damage(mk::PIG, 5.0), 2.0);
        assert_eq!(mk::offspring(mk::UMA, mk::ROBA), mk::RABA);
        assert_eq!(mk::offspring(mk::ROBA, mk::ROBA), mk::ROBA);
    }

    #[test]
    fn wild_uma_bucks_then_trusts() {
        let (mut srv, rx) = meadow();
        let v = uma(&mut srv, Vec3::new(2.5, 300.0, 0.5));
        let hp = mob(&srv, v).hp;
        assert!((15.0..=30.0).contains(&hp) && mob(&srv, v).max_hp() == hp);
        // Un objet qui n'est pas un aliment le fache.
        hold(&mut srv, items::STICK, 1);
        srv.interact(1, v);
        assert_eq!(mob(&srv, v).steed.rear, 20);
        assert_eq!(srv.clients[&1].riding, None);
        // Main vide : on monte.
        srv.mobs.iter_mut().find(|m| m.id == v).unwrap().steed.rear = 0;
        srv.clients.get_mut(&1).unwrap().inv[0] = None;
        srv.interact(1, v);
        assert_eq!(srv.clients[&1].riding, Some(v));
        // Il desarconne : la confiance monte de 5 a chaque fois, puis il l'accepte.
        let mut bucked = 0;
        for _ in 0..40_000 {
            run(&mut srv, 1);
            if mob(&srv, v).pet.owner.is_some() {
                break;
            }
            if srv.clients[&1].riding.is_none() {
                bucked += 1;
                let m = srv.mobs.iter_mut().find(|m| m.id == v).unwrap();
                m.steed.rear = 0;
                let p = m.pos;
                srv.clients.get_mut(&1).unwrap().pos = (p + Vec3::X * 1.5).to_array();
                srv.interact(1, v);
            }
        }
        let m = mob(&srv, v);
        assert!(m.pet.owner.is_some(), "il finit par faire confiance");
        assert!(bucked >= 1 && m.steed.temper == (bucked * 5).min(MAX_TEMPER));
        assert!(rx.try_iter().any(|msg| matches!(msg, ServerMsg::Info { ref text } if text.contains("confiance"))));
    }

    #[test]
    fn food_heals_grows_and_builds_trust() {
        let (mut srv, _rx) = meadow();
        let v = uma(&mut srv, Vec3::new(2.5, 300.0, 0.5));
        hold(&mut srv, items::WHEAT_ITEM, 5);
        srv.interact(1, v);
        // Sauvage et en pleine sante : le riz ne sert qu'a la confiance.
        assert_eq!(mob(&srv, v).steed.temper, 3);
        assert_eq!(srv.clients[&1].inv[0].map(|s| s.n), Some(4));
        // Apprivoise et en pleine sante : il ne mange pas.
        srv.mobs.iter_mut().find(|m| m.id == v).unwrap().pet.owner = Some("cle".into());
        srv.interact(1, v);
        assert_eq!(srv.clients[&1].inv[0].map(|s| s.n), Some(4));
        // Blesse, il mange et se soigne de 2.
        let max = mob(&srv, v).max_hp();
        srv.mobs.iter_mut().find(|m| m.id == v).unwrap().hp = max - 5.0;
        srv.interact(1, v);
        assert_eq!(mob(&srv, v).hp, max - 3.0);
        assert_eq!(mob(&srv, v).steed.temper, 6);
        // Le daikon dore le met en amour.
        hold(&mut srv, items::GOLDEN_DAIKON, 1);
        srv.interact(1, v);
        assert!(mob(&srv, v).love > 0.0);
        // Un petit grandit de 60 s.
        let foal = srv.next_drop;
        srv.spawn_mob(mk::UMA, Vec3::new(-3.5, 300.0, 0.5), -100.0, 20.0);
        hold(&mut srv, items::APPLE, 1);
        srv.interact(1, foal);
        assert_eq!(mob(&srv, foal).age, -40.0);
    }

    #[test]
    fn saddled_uma_runs_jumps_and_carries_gear() {
        let (mut srv, rx) = meadow();
        let v = uma(&mut srv, Vec3::new(2.5, 300.0, 0.5));
        {
            let m = srv.mobs.iter_mut().find(|m| m.id == v).unwrap();
            m.pet.owner = Some(owner_key(&srv.clients[&1].account));
            m.steed.stats = [20.0, 0.225, 0.7];
            m.yaw = 0.0;
        }
        // La selle, puis le bajo de diamant, se posent d'un clic.
        hold(&mut srv, items::SADDLE, 1);
        srv.interact(1, v);
        assert!(saddled(&srv.world, v));
        hold(&mut srv, items::BAJO_DIAMOND, 1);
        srv.interact(1, v);
        assert_eq!(armor_tier(&srv.world, v), 4);
        assert_eq!(defense(&srv.world, mob(&srv, v)), (11.0, 2.0));
        // La roba refuse le bajo, l'uma la malle.
        assert!(!gear_accepts(mk::ROBA, ARMOR_SLOT, items::BAJO_IRON) && gear_accepts(mk::UMA, ARMOR_SLOT, items::BAJO_IRON));
        // Main vide : en selle.
        srv.clients.get_mut(&1).unwrap().inv[0] = None;
        srv.interact(1, v);
        assert_eq!(srv.clients[&1].riding, Some(v));
        run(&mut srv, 5);
        assert!(rx.try_iter().any(|m| matches!(m, ServerMsg::Steed { hp: Some(_) })));
        // Au galop vers +z : 0,225 / (1 - 0,546) = 0,4956 bloc par tick, environ 9,9 blocs par seconde.
        {
            let c = srv.clients.get_mut(&1).unwrap();
            c.yaw = 0.0;
            c.steer = shared::proto::steer::FORWARD;
        }
        let z0 = mob(&srv, v).pos.z;
        run(&mut srv, 40);
        let z1 = mob(&srv, v).pos.z;
        run(&mut srv, 20);
        let pace = mob(&srv, v).pos.z - z1;
        assert!(z1 > z0 + 5.0);
        assert!((pace - 9.9).abs() < 0.6, "un uma moyen file a ~9,9 blocs par seconde : {pace}");
        // Le saut a pleine preparation : 0,7 bloc par tick, assez pour franchir plus de 2 blocs.
        srv.clients.get_mut(&1).unwrap().steer = 0;
        run(&mut srv, 30);
        let y0 = mob(&srv, v).pos.y;
        srv.ride_jump(1, 100);
        assert_eq!(mob(&srv, v).steed.rear, 20);
        let mut top: f64 = y0;
        for _ in 0..30 {
            run(&mut srv, 1);
            top = top.max(mob(&srv, v).pos.y);
        }
        assert!(top - y0 > 2.0 && top - y0 < 3.5, "hauteur du saut : {}", top - y0);
        // Maj + clic droit, a terre : le harnachement s'ouvre.
        srv.set_ride(1, None);
        let p = mob(&srv, v).pos;
        {
            let c = srv.clients.get_mut(&1).unwrap();
            c.pos = (p + Vec3::X * 1.5).to_array();
            c.sneaking = true;
        }
        srv.interact(1, v);
        assert_eq!(srv.clients[&1].window, Win::Mount(v));
        // Les cisailles otent le bajo, puis la selle.
        srv.close_window(1);
        hold(&mut srv, items::SHEARS, 1);
        srv.clients.get_mut(&1).unwrap().sneaking = false;
        srv.interact(1, v);
        assert_eq!(armor_tier(&srv.world, v), 0);
        assert!(saddled(&srv.world, v));
        srv.interact(1, v);
        assert!(!saddled(&srv.world, v));
        assert_eq!(srv.drops.len(), 2);
    }

    #[test]
    fn donkey_takes_a_chest_and_spills_it() {
        let (mut srv, _rx) = meadow();
        let v = srv.next_drop;
        srv.spawn_mob(mk::ROBA, Vec3::new(2.5, 300.0, 0.5), 0.0, 20.0);
        srv.mobs.iter_mut().find(|m| m.id == v).unwrap().pet.owner = Some("cle".into());
        hold(&mut srv, CHEST as u16, 1);
        srv.interact(1, v);
        assert!(mob(&srv, v).steed.chest);
        assert_eq!(srv.world.cargo[&v].len(), 2 + PACK_SLOTS);
        srv.world.cargo.get_mut(&v).unwrap()[5] = Some(Stack::new(items::APPLE, 7));
        let saves = srv.mob_saves();
        let save = saves.iter().find(|s| s.kind == mk::ROBA).unwrap();
        assert_eq!(save.cargo.len(), PACK_SLOTS);
        // Il meurt : la malle, la pomme et le cuir eventuel tombent.
        srv.mobs.iter_mut().find(|m| m.id == v).unwrap().hp = 0.0;
        run(&mut srv, 1);
        assert!(srv.drops.iter().any(|d| d.stack.id == CHEST as u16));
        assert!(srv.drops.iter().any(|d| d.stack.id == items::APPLE && d.stack.n == 7));
        // Sauvegardee, la roba garde sa malle et ses qualites.
        let mut back = Server::new(7, None);
        back.world.ensure((0, 0));
        let id = back.next_drop;
        back.restore_mob(save.clone());
        let m = back.mobs.iter().find(|m| m.id == id).unwrap();
        assert!(m.steed.chest && m.steed.stats[1] == 0.175);
        assert_eq!(back.world.cargo[&id][5], Some(Stack::new(items::APPLE, 7)));
    }

    #[test]
    fn horse_and_donkey_make_a_sterile_mule() {
        let (mut srv, _rx) = meadow();
        let a = uma(&mut srv, Vec3::new(2.5, 300.0, 0.5));
        let b = srv.next_drop;
        srv.spawn_mob(mk::ROBA, Vec3::new(3.5, 300.0, 0.5), 0.0, 20.0);
        for id in [a, b] {
            let m = srv.mobs.iter_mut().find(|m| m.id == id).unwrap();
            m.pet.owner = Some("cle".into());
            m.hp = m.max_hp();
            m.love = mk::LOVE_TIME;
        }
        for _ in 0..4 {
            srv.breed_cycle();
        }
        let mule = srv.mobs.iter().find(|m| m.kind == mk::RABA).expect("un raba");
        assert!(mule.age < 0.0 && mule.pet.owner.is_none());
        assert!((0.1125..=0.3375).contains(&mule.steed.stats[1]));
        assert!(!mule.can_mate());
    }

    #[test]
    fn pig_with_saddle_follows_the_stick() {
        let (mut srv, _rx) = meadow();
        let v = srv.next_drop;
        srv.spawn_mob(mk::PIG, Vec3::new(2.5, 300.0, 0.5), 0.0, 10.0);
        // Sans selle, la main vide ne fait rien ; la selle se pose, puis on monte.
        srv.interact(1, v);
        assert_eq!(srv.clients[&1].riding, None);
        hold(&mut srv, items::SADDLE, 1);
        srv.interact(1, v);
        assert!(saddled(&srv.world, v));
        hold(&mut srv, items::DAIKON_STICK, 1);
        srv.interact(1, v);
        assert_eq!(srv.clients[&1].riding, Some(v));
        srv.clients.get_mut(&1).unwrap().yaw = std::f64::consts::FRAC_PI_2;
        run(&mut srv, 30);
        let x1 = mob(&srv, v).pos.x;
        run(&mut srv, 20);
        let pace = mob(&srv, v).pos.x - x1;
        // 0,25 x 0,225 / 0,454 = 0,124 bloc par tick : 2,5 blocs par seconde.
        assert!((pace - 2.48).abs() < 0.3, "allure du sanglier : {pace}");
        // Le coup de baton l'emballe et use le baton de 7.
        assert!(srv.stick_boost(1));
        assert!(!srv.stick_boost(1));
        assert_eq!(srv.clients[&1].inv[0].map(|s| s.dur), Some(25 - 7));
        // L'elan culmine a mi-course : 2,15 fois plus vite.
        srv.mobs.iter_mut().find(|m| m.id == v).unwrap().steed.boost = Some((0, 200));
        run(&mut srv, 80);
        let x2 = mob(&srv, v).pos.x;
        run(&mut srv, 20);
        assert!(mob(&srv, v).pos.x - x2 > pace * 1.3, "emballe, il va plus vite");
    }
}
