//! Les montures, comme AbstractHorse, Horse, Donkey, Mule, AbstractChestedHorse, Llama, LlamaSpit, Camel, CamelAi, Pig
//! et ItemBasedSteering de Minecraft 26.3.
//!
//! L'uma (le cheval), la roba (l'ane) et le raba (le mulet) :
//! - ils naissent dans les plaines, en hardes de 2 a 6 uma (poids 5) ou de 1 a 3 roba (poids 1). Chacun tire sa
//!   vie (15 a 30) ; l'uma tire aussi sa vitesse (0,1125 a 0,3375 bloc par tick) et son saut (0,4 a 1), la roba et
//!   le raba vont a 0,175 et sautent a 0,5 ;
//! - sauvage, il se laisse monter d'une main vide, puis court en tous sens (1,2) ; une fois sur cinquante par tick,
//!   il fait confiance a son cavalier si un tirage sur 100 tombe sous sa confiance, sinon elle monte de 5 et il le
//!   desarconne en se cabrant. Tout objet qui n'est pas un aliment le fache (il se cabre) ;
//! - les aliments soignent, font grandir un petit et donnent confiance : riz (2 PV, 20 s, +3), kuromitsu (1, 30 s,
//!   +3), pomme et daikon (3, 60 s, +3), daikon dore (4, 60 s, +5 ; il met en amour un equide apprivoise adulte),
//!   botte de wara (20 PV, 180 s).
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
//! La kamoshika (le lama) :
//! - elle nait dans les Alpes, en hardes de 4 a 6 (poids 5) qui partagent leur toison (creme, blanche, brune, grise) ;
//!   sa force (1 a 3, 1 a 5 une fois sur 25) fixe sa malle : trois cases par point ;
//! - elle se monte et s'apprivoise comme l'uma, mais sa confiance plafonne a 30 ; elle ne prend pas de selle et ne
//!   se mene pas : apprivoisee et montee, elle va ou elle veut ; elle ne broute pas ;
//! - elle mange le riz (2 PV, 10 s, +3) et la botte de wara (10 PV, 90 s, +6 ; elle met en amour une kamoshika
//!   apprivoisee adulte), suit qui tient une botte de wara (a 1,25) ;
//! - qui la frappe recoit un crachat (une fois) ; elle vise aussi les okami sauvages a 10 blocs : elle approche a
//!   1,25 jusqu'a 20 blocs, s'arrete quand elle voit sa cible depuis 5 ticks, crache toutes les 40 ticks. Le
//!   crachat part a 1,5 bloc par tick vers le tiers de la hauteur de la cible (releve de 0,2 par bloc), avec un jeu
//!   de 10, tombe de 0,06 par tick, blesse de 1 et se perd dans l'eau ou contre un bloc ;
//! - son petit a la force d'un tirage jusqu'a la plus forte de ses parents (plus un, 3 fois sur 100) et la toison
//!   de l'un d'eux ; a sa mort, elle laisse 0 a 2 cuirs.
//!
//! Le rakuda (le chameau) :
//! - il nait dans les dunes, seul (poids 1) ; toujours apprivoise : 32 PV, 0,09 de vitesse, 0,42 de saut ;
//! - deux places : son conducteur devant, un passager derriere ; selle, il se mene. Le saut devient un elan : au
//!   sol, sans elan dans les 55 derniers ticks, il bondit en avant de 22,2222 x la preparation x sa vitesse et en
//!   hauteur de 1,4285 x la preparation x son saut ; son cavalier qui court lui ajoute 0,1 de vitesse quand l'elan
//!   est pret ; il gravit 1,5 bloc ; il ne se cabre jamais ;
//! - il s'assied de lui-meme (20 s au moins dans une posture, au sol, hors de l'eau, sans conducteur) ; assis, il ne
//!   bouge plus, et ses passagers sont 1,23 bloc plus bas ; il met 40 ticks a s'asseoir, 52 a se relever ; il se
//!   leve quand son conducteur pousse en avant, et d'un coup quand on le frappe ou dans l'eau ;
//! - le cactus le soigne (2 PV), fait grandir un petit (10 s), le met en amour ; il le suit (a 1,25) ; son petit
//!   a les qualites de son espece ; il ne laisse rien a sa mort que sa selle.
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
/// Le crachat de la kamoshika : son genre de projectile, sa vitesse (blocs par seconde), son jeu, sa portee.
pub(crate) const SPIT: shared::mobs::Espece = 10;
const SPIT_SPEED: f64 = 30.0;
const SPIT_SPREAD: f64 = 10.0;
const SPIT_RANGE: f64 = 20.0;

/// Ce qui fait d'une creature une monture.
#[derive(Clone, Debug, Default)]
pub(crate) struct Steed {
    /// Ce que les bottes de son cavalier ajoutent a son pas (0 sans santiags).
    pub entrain: f64,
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
    /// La force d'une kamoshika (1 a 5) : trois cases de malle par point.
    pub strength: u8,
    /// Ce que vise la kamoshika, et si c'est une vengeance (elle s'arrete apres un crachat) ou une chasse.
    pub foe: Option<(compagnons::Foe, bool)>,
    /// RangedAttackGoal : ticks avant le prochain crachat (negatif : pas encore arme), ticks de vue de la cible.
    pub spit: i32,
    pub seen: i32,
    /// Le rakuda : assis, ticks passes dans sa posture, ticks avant le prochain elan.
    pub sit: bool,
    pub pose: i32,
    pub dash: i32,
    /// Menee par la creature qui la monte (Mob.getControllingPassenger) : la vitesse voulue, en part de la sienne, et
    /// ou regarder ; demandee au tick d'avant.
    pub led: Option<(Vec3, Option<Vec3>)>,
    /// Le hone-uma ne de la foudre : un piege, et les ticks depuis sa naissance (il s'en va passe 18 000).
    pub trap: Option<u32>,
}
crate::coutures::suit!(Steed: crazy, led);

impl Steed {
    /// Une monture qui nait : le rakuda debout, posture achevee.
    pub(crate) fn new(stats: [f64; 3], strength: u8) -> Steed {
        Steed { stats, strength, pose: mk::STAND_UP, spit: -1, ..Default::default() }
    }
}

/// Le rakuda refuse de bouger (refuseToMove) : assis, ou en train de s'asseoir ou de se relever.
pub(crate) fn settled(m: &Mob) -> bool {
    mk::camel_kind(m.kind) && (m.steed.sit || m.steed.pose < mk::STAND_UP)
}

/// Une monture apprivoisee : un maitre, ou un rakuda (qui l'est toujours).
pub(crate) fn tamed(m: &Mob) -> bool {
    m.pet.owner.is_some() || mk::camel_kind(m.kind)
}

/// Le cavalier d'une monture, vu au debut du tick.
pub(crate) struct Rider {
    pub id: u32,
    pub key: String,
    pub yaw: f64,
    pub keys: u8,
    /// Son tangage (l'omugai va ou il regarde).
    pub pitch: f64,
    /// Il tient le daikon au bout d'un baton (dans l'une ou l'autre main).
    pub stick: bool,
    /// L'allure que lui donnent les bottes de son cavalier (les santiags).
    pub eperons: f64,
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
    /// La kamoshika vise : ou elle va, ou elle regarde.
    Aim(Vec3, Vec3),
}

/// Le nombre de cases du harnachement : une pour le sanglier et le rakuda (la selle), deux pour un equide, quinze de
/// plus pour la malle (trois par point de force pour la kamoshika).
pub(crate) fn gear_slots(kind: shared::mobs::Espece, chest: bool, strength: u8) -> usize {
    match kind {
        mk::PIG | mk::YOGAN_GANI | mk::RAKUDA | mk::MIIRA_RAKUDA => 1,
        k if mk::omugai_kind(k) => 2,
        mk::KAMOSHIKA if chest => 2 + 3 * strength.clamp(1, 5) as usize,
        k if mk::chested(k) && chest => 2 + PACK_SLOTS,
        k if mk::equine(k) => 2,
        _ => 0,
    }
}

/// La selle aux deux etriers ajoute neuf cases au harnachement d'un cheval, d'une roba ou d'un raba.
pub(crate) const SACOCHES: usize = 9;

/// Prend-il la selle aux deux etriers ?
fn a_sacoches(kind: shared::mobs::Espece) -> bool {
    mk::equine(kind) && !mk::camel_kind(kind) && kind != mk::KAMOSHIKA && mk::saddleable(kind)
}

/// Le nombre de cases du harnachement de `m`, sacoches comprises.
pub(crate) fn gear_total(m: &Mob, gear: &[Slot]) -> usize {
    let sacoches = a_sacoches(m.kind) && gear.first().copied().flatten().is_some_and(|s| s.id == shared::apport::SELLE_ETRIERS);
    gear_slots(m.kind, m.steed.chest, m.steed.strength) + if sacoches { SACOCHES } else { 0 }
}

/// Ce que portent ses paniers et ses sacoches.
pub(crate) fn paniers(m: &Mob, gear: &[Slot]) -> Option<shared::rangement::Dedans> {
    let sacoches = gear_total(m, gear) > gear_slots(m.kind, m.steed.chest, m.steed.strength);
    let malle = gear_slots(m.kind, m.steed.chest, m.steed.strength) > 2;
    shared::rangement::de_la_bete(m.kind, m.steed.strength, malle, sacoches)
}

/// La monture porte sa selle.
pub(crate) fn saddled(world: &World, id: u32) -> bool {
    world.cargo.get(&id).and_then(|s| s.get(SADDLE_SLOT)).is_some_and(|s| s.is_some_and(|st| matches!(st.id, items::SADDLE | shared::apport::SELLE_ETRIERS)))
}

/// La matiere du bajo porte (0 : aucun).
pub(crate) fn armor_tier(world: &World, id: u32) -> u8 {
    world.cargo.get(&id).and_then(|s| s.get(ARMOR_SLOT)).copied().flatten().and_then(|st| items::bajo(st.id).or_else(|| items::omugai_yoroi(st.id))).unwrap_or(0)
}

/// L'armure d'une creature (points, robustesse) : celle de son espece, plus le bajo d'un uma (d'un hone-uma, d'un
/// kusare-uma) et le kabuto qu'elle porte.
pub(crate) fn defense(world: &World, m: &Mob) -> (f64, f64) {
    let (a, t, _) = if mk::wears_bajo(m.kind) || mk::omugai_kind(m.kind) { items::bajo_defense(armor_tier(world, m.id)) } else { (0.0, 0.0, 0.0) };
    // Son casque et le reste de son armure, comme celle d'un joueur.
    let worn = [m.head, m.wear[0], m.wear[1], m.wear[2]];
    let points: f64 = worn.iter().flatten().map(|st| items::armor_points(st.id)).sum();
    let tough: f64 = worn.iter().flatten().map(|st| items::armor_toughness(st.id)).sum();
    // Le yogan-nuppeppo : 3 par taille.
    let magma = if m.kind == mk::YOGAN_NUPPE { mk::nuppe::magma_armor(m.size.max(1)) } else { 0.0 };
    // La sazae-oni fermee : 20 de plus (voir `sazae`).
    let shell = if super::sazae::shut(m) { super::sazae::COVERED_ARMOR } else { 0.0 };
    (m.armor_pts() + magma + shell + a + points, t + tough)
}

/// La marche d'une monture, en blocs par seconde : celle de son attribut de vitesse (voir `mk::ground`).
pub(crate) fn walk_speed(m: &Mob) -> f64 {
    if mk::equine(m.kind) && m.steed.stats[1] > 0.0 {
        mk::ground(m.steed.stats[1])
    } else {
        mk::speed(m.kind)
    }
}

/// Une monture de passage, qui s'en va comme un monstre (removeWhenFarAway) : le kusare-uma sauvage qu'on n'a pas
/// touche, le hone-uma du piege.
pub(crate) fn fleeting(m: &Mob) -> bool {
    m.leash.to.is_none() && ((matches!(m.kind, mk::KUSARE_UMA | mk::MIIRA_RAKUDA) && !m.pet.kept && (m.kind == mk::MIIRA_RAKUDA || !tamed(m))) || m.steed.trap.is_some())
}

/// Le compte que porte une monture apprivoisee sans maitre (les hone-uma du piege, setTamed sans proprietaire).
pub(crate) const NO_MASTER: &str = "*";

/// Ce qu'accepte une case du harnachement : la selle en 0 (sauf sur la kamoshika), un bajo en 1 (sur un uma), tout
/// dans la malle.
pub(crate) fn gear_accepts(kind: shared::mobs::Espece, slot: usize, id: shared::items::Id) -> bool {
    match slot {
        SADDLE_SLOT => id == items::SADDLE && mk::saddleable(kind) || id == shared::apport::SELLE_ETRIERS && a_sacoches(kind),
        ARMOR_SLOT => (mk::wears_bajo(kind) && items::bajo(id).is_some()) || (mk::omugai_kind(kind) && items::omugai_yoroi(id).is_some()),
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
fn ration(kind: shared::mobs::Espece, id: shared::items::Id) -> (f64, f64, i32, bool) {
    let wara = id == WARA as shared::items::Id;
    match kind {
        mk::KAMOSHIKA if id == items::WHEAT_ITEM => (2.0, 10.0, 3, false),
        mk::KAMOSHIKA if wara => (10.0, 90.0, 6, true),
        mk::RAKUDA if id == CACTUS as shared::items::Id => (2.0, 10.0, 0, true),
        // La patte d'usagi soigne le miira-rakuda (il ne s'accouple pas).
        mk::MIIRA_RAKUDA if id == items::USAGI_FOOT => (2.0, 10.0, 0, false),
        mk::KAMOSHIKA | mk::RAKUDA | mk::MIIRA_RAKUDA => (0.0, 0.0, 0, false),
        _ if wara => (20.0, 180.0, 0, false),
        _ => match id {
            items::WHEAT_ITEM => (2.0, 20.0, 3, false),
            items::KUROMITSU => (1.0, 30.0, 3, false),
            items::APPLE | items::CARROT_ITEM => (3.0, 60.0, 3, false),
            items::GOLDEN_DAIKON => (4.0, 60.0, 5, true),
            // Le beni-tengu-take du kusare-uma : 3 PV, +3 de confiance.
            id if id == BENITENGU as shared::items::Id => (3.0, 0.0, 3, false),
            _ => (0.0, 0.0, 0, false),
        },
    }
}

/// L'appat au bout d'un baton qui mene cette monture : le daikon pour le sanglier, le reishi pour le yōgan-gani.
pub(crate) fn stick_of(kind: shared::mobs::Espece) -> shared::items::Id {
    if kind == mk::YOGAN_GANI {
        items::REISHI_STICK
    } else {
        items::DAIKON_STICK
    }
}

/// L'elan du sanglier emballe (ItemBasedSteering.boostFactor) : 1 + 1,15 x sin(pi x avancement).
fn boost_factor(boost: Option<(i32, i32)>) -> f64 {
    boost.map_or(1.0, |(t, total)| 1.0 + 1.15 * (t as f64 / total.max(1) as f64 * std::f64::consts::PI).sin())
}

/// L'etat visible d'une monture (voir `shared::mobs::steed`) ; le sanglier ne montre que sa selle.
pub(crate) fn shown_state(m: &Mob, world: &World) -> Option<i16> {
    use mk::steed::*;
    if !mk::equine(m.kind) && !mk::stick_steed(m.kind) && !mk::omugai_kind(m.kind) {
        return None;
    }
    let s = &m.steed;
    let mut flags = 0;
    if tamed(m) {
        flags |= TAME;
    }
    if saddled(world, m.id) {
        flags |= SADDLE;
    }
    if s.chest {
        flags |= CHEST;
    }
    if s.rear > 0 || (mk::camel_kind(m.kind) && s.sit) || (m.kind == mk::YOGAN_GANI && m.gani.cold) {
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
/// freinee de 2 %) et le frein du sol (glissance x 0,91 ; 0,91 en l'air ; 0,8 dans l'eau). Le rakuda assis ne bouge
/// pas ; son saut est un elan (Camel.executeRidersJump). Renvoie (au sol, mur heurte, chute encaissee a
/// l'atterrissage, et sur quel bloc).
pub(crate) fn ridden_step(world: &World, m: &mut Mob, yaw: f64, keys: u8, wet: bool) -> (bool, bool, Option<(f64, B)>) {
    use shared::proto::steer::*;
    let pig = mk::stick_steed(m.kind);
    let camel = mk::camel_kind(m.kind);
    let still = settled(m);
    let (hw, h) = m.dims();
    if !still {
        m.yaw = yaw;
    }
    let axis = |a: u8, b: u8| (keys & a != 0) as i32 as f64 - (keys & b != 0) as i32 as f64;
    let (mut strafe, mut fwd) = if pig { (0.0, 1.0) } else { (axis(LEFT, RIGHT) * 0.5, axis(FORWARD, BACK)) };
    if fwd <= 0.0 {
        fwd *= 0.25;
    }
    let on_ground = m.on_ground;
    let s = &mut m.steed;
    // Cabre sans avoir saute (fache), il ne bouge plus ; le rakuda assis non plus.
    if (on_ground && s.jump == 0.0 && s.rear > 0 && !s.slide) || still {
        (strafe, fwd) = (0.0, 0.0);
    }
    let speed = if m.kind == mk::YOGAN_GANI {
        // Le yōgan-gani : 0,55 de son pas, 0,35 quand il grelotte (et son pas y perd deja 34 %).
        let cold = m.gani.cold;
        0.175 * if cold { 0.66 * 0.35 } else { 0.55 } * boost_factor(s.boost)
    } else if pig {
        0.25 * 0.225 * boost_factor(s.boost)
    } else if camel && keys & SPRINT != 0 && s.dash == 0 {
        s.stats[1] + 0.1
    } else {
        s.stats[1]
    } * (1.0 + s.entrain);
    let mut v = m.vel * DT;
    if still && on_ground {
        (v.x, v.z) = (0.0, 0.0);
    }
    let (sn, cs) = m.yaw.sin_cos();
    // Le saut prepare part du sol (executeRidersJump) ; celui du rakuda est un elan, qui s'ajoute.
    if on_ground {
        if s.jump > 0.0 && camel && !still {
            // (Un dromadaire lance fait ses soixante-cinq kilometres a l'heure, pas plus.)
            v.x += sn * 8.0 * s.jump * s.stats[1];
            v.z += cs * 8.0 * s.jump * s.stats[1];
            v.y += 0.45 * s.jump * s.stats[2];
            s.dash = mk::DASH_COOLDOWN;
        } else if s.jump > 0.0 && !pig && !camel && !wet {
            // Le meilleur sauteur passe deux metres ; un cheval ordinaire, un metre et quart.
            v.y = 0.31 * s.stats[2] * s.jump;
            if fwd > 0.0 {
                v.x += sn * 0.08 * s.jump;
                v.z += cs * 0.08 * s.jump;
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
    let step = if pig {
        STEP
    } else if camel {
        1.5
    } else {
        1.0
    };
    let r = move_body(world, &mut m.pos, &mut vel, hw, h, step, DT);
    let mut v = vel * DT;
    if wet && m.kind == mk::HONE_UMA {
        // Le hone-uma ne flotte pas : il marche au fond, presque sans etre freine (getWaterSlowDown 0,96), et coule
        // doucement (la pesanteur au seizieme).
        v.x *= 0.96;
        v.z *= 0.96;
        v.y = v.y * 0.8 - shared::physics::G * DT * DT / 5.0;
    } else if wet {
        v.x *= 0.8;
        v.z *= 0.8;
        v.y = (v.y + 0.035).min(0.1);
    } else {
        v.y -= shared::physics::G * DT * DT;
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
            let floor = world.get(cell(m.pos - Vec3::Y * 0.2)).map_or(AIR, |x| x.0);
            landed = Some((s.fall, floor));
        }
        s.fall = 0.0;
    } else if dy < 0.0 {
        s.fall -= dy;
    }
    (r.on_ground, r.hit_wall, landed)
}

/// Ce que laisse passer un sol de la chute qu'on y fait : un cinquieme sur la botte de wara (HayBlock.fallOn).
pub(crate) fn fall_modifier(floor: B) -> f64 {
    if floor == WARA {
        0.2
    } else {
        1.0
    }
}

/// Les degats d'une chute pour une monture : l'equide tombe sans mal jusqu'a 6 blocs et n'encaisse que la moitie
/// au-dela (calculateFallDamage) ; le sanglier, des 3 blocs ; `k` : ce que laisse passer le sol.
pub(crate) fn fall_damage(kind: shared::mobs::Espece, fall: f64, k: f64) -> f64 {
    // Le gama amortit 5 blocs de plus (Frog.getMaxFallDistance).
    let (safe, half) = if mk::equine(kind) {
        (6.0, 0.5)
    } else if kind == mk::GAMA {
        (8.0, 1.0)
    // Le kitsune, de 5 blocs (Fox.getMaxFallDistance... safeFallDistance 5).
    } else if kind == mk::KITSUNE {
        (5.0, 1.0)
    // Le yamaneko et le Nio ne craignent pas les chutes (fall_damage_immune, IronGolem.causeFallDamage).
    } else if matches!(kind, mk::YAMANEKO | mk::NIO) {
        (f64::INFINITY, 1.0)
    } else {
        (3.0, 1.0)
    };
    ((fall + 1e-6 - safe) * half * k).floor().max(0.0)
}

impl Server {
    /// Les cavaliers des montures (leur premier passager, un joueur), au debut du tick des creatures.
    pub(crate) fn steed_riders(&self) -> HashMap<u32, Rider> {
        self.mobs
            .iter()
            .filter(|m| (mk::equine(m.kind) || mk::stick_steed(m.kind) || mk::omugai_kind(m.kind) || m.kind == mk::ITTAN_MOMEN) && m.hp > 0.0)
            .filter_map(|m| match m.ride.seats.first() {
                Some(crate::bateau::Seat::Player(p)) => self.clients.get(p).filter(|c| c.ready && !c.dead && c.dim == self.dim && c.riding == Some(m.id)).map(|c| {
                    let want = stick_of(m.kind);
                    let stick = c.held() == Some(want) || c.offhand.is_some_and(|st| st.id == want);
                    (m.id, Rider { id: *p, key: owner_key(&c.account), yaw: c.yaw, pitch: c.pitch, keys: c.steer, stick, eperons: shared::usa::habits::eperons(&c.armor) })
                }),
                _ => None,
            })
            .collect()
    }

    /// Les qualites, la force et la robe d'un equide qui nait (une harde partage sa robe : voir `naissance`).
    pub(crate) fn steed_birth(&mut self, kind: shared::mobs::Espece) -> (Steed, u8) {
        if !mk::equine(kind) {
            return (Steed::default(), 0);
        }
        let stats = mk::steed_stats(kind, || self.rng.d());
        let strength = if kind == mk::KAMOSHIKA { mk::llama_strength(|| self.rng.d()) } else { 0 };
        let variant = match kind {
            mk::UMA => self.rng.range(0, mk::ROBES as i32) as u8 | (self.rng.range(0, mk::MARKINGS as i32) as u8) << 4,
            mk::KAMOSHIKA => self.rng.range(0, mk::FLEECES as i32) as u8,
            _ => 0,
        };
        (Steed::new(stats, strength), variant)
    }

    /// Une harde d'uma ou de kamoshika, un groupe d'usagi partagent leur robe (HorseGroupData, LlamaGroupData,
    /// RabbitGroupData) : la premiere nee donne la sienne aux suivantes.
    pub(crate) fn herd_robe(&mut self, id: u32, robe: &mut Option<u8>) {
        let Some(m) = self.mobs.iter_mut().find(|m| m.id == id && matches!(m.kind, mk::UMA | mk::KAMOSHIKA | mk::USAGI)) else { return };
        // Le mustang d'Amerique est un uma d'autres robes : creme, alezan, gris ou blanc, souvent pie ou mouchete.
        if m.kind == mk::UMA && shared::terre::sol(self.dim).is_some() {
            let fond = [1u8, 2, 2, 3, 5, 0][self.rng.range(0, 6) as usize];
            let marque = [2u8, 2, 2, 3, 4, 1, 0][self.rng.range(0, 7) as usize];
            m.pet.variant = fond | marque << 4;
        }
        match *robe {
            Some(r) => m.pet.variant = (m.pet.variant & !15) | r,
            None => *robe = Some(m.pet.variant & 15),
        }
    }

    /// La foudre qui tombe en piege (ServerLevel.tickThunder) : un hone-uma piege, sans blessure ni feu.
    pub(crate) fn trap_horse(&mut self, at: Vec3) {
        self.broadcast(ServerMsg::Lightning { pos: at.to_array() }, None);
        let id = self.next_drop;
        self.spawn_mob(mk::HONE_UMA, at, 0.0, mk::max_hp(mk::HONE_UMA));
        if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id && m.kind == mk::HONE_UMA) {
            m.steed.trap = Some(0);
        }
    }

    /// Le piege se referme (SkeletonTrapGoal.tick) : la foudre (sans mal) tombe sur le hone-uma, qui devient
    /// apprivoise ; un samourai squelette en selle, coiffe d'un kabuto de fer, et trois autres hone-uma montes de
    /// meme, lances au hasard autour (triangle de 1,1485 bloc par tick) ; tous intouchables 60 ticks, et ils restent.
    pub(crate) fn spring_trap(&mut self, id: u32) {
        let Some(m) = self.mobs.iter_mut().find(|m| m.id == id && m.hp > 0.0) else { return };
        m.steed.trap = None;
        m.pet.owner = Some(NO_MASTER.to_string());
        m.age = 0.0;
        let at = m.pos;
        self.broadcast(ServerMsg::Lightning { pos: at.to_array() }, None);
        self.trap_rider(id, at);
        for _ in 0..3 {
            let horse = self.next_drop;
            self.spawn_mob(mk::HONE_UMA, at, 0.0, mk::max_hp(mk::HONE_UMA));
            let push = Vec3::new(1.1485 * (self.rng.d() - self.rng.d()), 0.0, 1.1485 * (self.rng.d() - self.rng.d())) * TPS as f64;
            let Some(h) = self.mobs.iter_mut().find(|m| m.id == horse && m.kind == mk::HONE_UMA) else { continue };
            h.hurt_cd = 3.0;
            h.pet.kept = true;
            h.pet.owner = Some(NO_MASTER.to_string());
            h.vel += push;
            self.trap_rider(horse, at);
        }
    }

    /// Un cavalier du piege : un samourai squelette au kabuto de fer, sur le hone-uma `horse`.
    fn trap_rider(&mut self, horse: u32, at: Vec3) {
        let rider = self.next_drop;
        self.spawn_mob(mk::SKELETON, at, 0.0, mk::max_hp(mk::SKELETON));
        let Some(s) = self.mobs.iter_mut().find(|m| m.id == rider && m.kind == mk::SKELETON) else { return };
        s.hurt_cd = 3.0;
        s.pet.kept = true;
        s.head = Some(Stack::new(items::armor_id(items::HEAD, 2), 1));
        s.seat = Some(horse);
        if let Some(h) = self.mobs.iter_mut().find(|m| m.id == horse) {
            h.ride.seats.push(crate::bateau::Seat::Mob(rider));
        }
    }

    /// Un kusare-uma ne la nuit : un oni en selle, un hoko de fer en main (ZombieHorse.finalizeSpawn).
    pub(crate) fn zombie_jockey(&mut self, horse: u32) {
        let Some(at) = self.mobs.iter().find(|m| m.id == horse).map(|m| m.pos) else { return };
        let rider = self.next_drop;
        self.spawn_mob(mk::ZOMBIE, at, 0.0, mk::max_hp(mk::ZOMBIE));
        let Some(o) = self.mobs.iter_mut().find(|m| m.id == rider && m.kind == mk::ZOMBIE) else { return };
        o.hand = Some(Stack::new(items::HOKO_IRON, 1));
        o.seat = Some(horse);
        if let Some(h) = self.mobs.iter_mut().find(|m| m.id == horse) {
            h.ride.seats.push(crate::bateau::Seat::Mob(rider));
        }
    }

    /// Une monture qu'on frappe : la kamoshika prend pour cible qui l'a frappee (sauf un createur) ; le rakuda se
    /// leve d'un coup.
    pub(crate) fn steed_struck(&mut self, mob_id: u32, foe: compagnons::Foe) {
        let fair = match foe {
            compagnons::Foe::Player(p) => self.clients.get(&p).is_some_and(|c| !shared::rules::invulnerable(c.mode)),
            compagnons::Foe::Mob(o) => o != mob_id,
        };
        let Some(m) = self.mobs.iter_mut().find(|m| m.id == mob_id && m.hp > 0.0) else { return };
        match m.kind {
            mk::KAMOSHIKA if fair => m.steed.foe = Some((foe, true)),
            k if mk::camel_kind(k) => {
                m.steed.sit = false;
                m.steed.pose = mk::STAND_UP;
            }
            _ => {}
        }
    }

    /// Clic droit sur un equide ou un sanglier (AbstractHorse.mobInteract, Horse, AbstractChestedHorse, Pig).
    /// Vrai si c'est traite ici ; sinon la vie animale commune s'en charge (le sanglier qu'on nourrit).
    pub(crate) fn steed_interact(&mut self, id: u32, mob_id: u32) -> bool {
        let Some(c) = self.clients.get(&id) else { return false };
        let Some(m) = self.mobs.iter_mut().find(|m| m.id == mob_id && (mk::equine(m.kind) || mk::stick_steed(m.kind)) && m.hp > 0.0) else { return false };
        // Le kusare-uma qu'on touche ne s'en va plus (ZombieHorse.interact) ; le hone-uma sauvage ne se laisse pas
        // approcher (SkeletonHorse.mobInteract).
        if matches!(m.kind, mk::KUSARE_UMA | mk::MIIRA_RAKUDA) {
            m.pet.kept = true;
        }
        if m.kind == mk::HONE_UMA && !tamed(m) {
            return true;
        }
        let m = &*m;
        // En selle, le meme geste fait descendre.
        if c.riding == Some(mob_id) {
            self.set_ride(id, None);
            return true;
        }
        if c.dead || c.eye().distance(m.pos) > 6.0 {
            return true;
        }
        let (item, sneaking) = (c.held(), c.sneaking);
        let (kind, baby, tame, ridden, chest) = (m.kind, m.age < 0.0, tamed(m), !m.ride.seats.is_empty(), m.steed.chest);
        let saddle = saddled(&self.world, mob_id);
        let armored = armor_tier(&self.world, mob_id) > 0;
        let food = item.is_some_and(|h| mk::food(kind, h));
        if mk::camel_kind(kind) {
            // Camel.mobInteract : Maj ouvre son harnachement ; la selle se pose, les cisailles l'otent ; le cactus le
            // nourrit ; sinon on monte, tant qu'il reste une des deux places.
            if sneaking && !baby {
                self.open_steed(id, mob_id);
            } else if item == Some(items::SADDLE) && !saddle && !baby {
                self.put_gear(id, mob_id, SADDLE_SLOT);
            } else if item == Some(items::SHEARS) && saddle && !ridden {
                self.shear_gear(id, mob_id);
            } else if let Some(h) = item.filter(|_| food) {
                self.feed_steed(id, mob_id, h);
            } else if !baby {
                self.mount(id, mob_id);
            }
            return true;
        }
        if mk::stick_steed(kind) {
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
                if mk::chested(kind) && h == CHEST as shared::items::Id && !chest {
                    self.put_chest(id, mob_id);
                    return true;
                }
                if h == items::SHEARS && (armored || saddle) {
                    self.shear_gear(id, mob_id);
                    return true;
                }
                if !saddle && gear_accepts(kind, SADDLE_SLOT, h) {
                    self.put_gear(id, mob_id, SADDLE_SLOT);
                    return true;
                }
                if mk::wears_bajo(kind) && items::bajo(h).is_some() && !armored {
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
    pub(super) fn mount(&mut self, id: u32, v: u32) {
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
        if let Some(m) = self.mobs.iter_mut().find(|m| m.id == v && mk::rears(m.kind)) {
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
        let gear = self.world.cargo.entry(v).or_insert_with(Vec::new);
        // Elle grandit ici ; ce qui deborde quand la selle s'en va tombe au battement suivant (voir `croisees`).
        let n = gear_total(m, gear).max(gear.len());
        gear.resize(n, None);
        Some(gear)
    }

    /// La selle ou le bajo tenus en main se posent sur la monture.
    pub(super) fn put_gear(&mut self, id: u32, v: u32, slot: usize) {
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

    /// La malle se fixe sur la roba ou le raba (quinze cases de plus), ou sur la kamoshika (trois par point de force).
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
    pub(super) fn shear_gear(&mut self, id: u32, v: u32) {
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
    fn feed_steed(&mut self, id: u32, v: u32, item: shared::items::Id) {
        let Some(m) = self.mobs.iter_mut().find(|m| m.id == v) else { return };
        let (heal, grow, temper, love) = ration(m.kind, item);
        let tame = tamed(m);
        let max_temper = mk::max_temper(m.kind);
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
        if m.age < 0.0 && grow > 0.0 && !m.age_lock && !shared::temps::vraie(m.kind) {
            m.age = (m.age + grow).min(0.0);
            if m.age >= 0.0 {
                grown = Some(Self::mob_msg(m));
            }
            used = true;
        }
        if temper > 0 && (used || !tame) && m.steed.temper < max_temper {
            m.steed.temper = (m.steed.temper + temper).min(max_temper);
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
    /// le raba, la malle pour la kamoshika, la selle pour le rakuda.
    pub(crate) fn open_steed(&mut self, id: u32, v: u32) {
        if self.gear_mut(v).is_none() {
            return;
        }
        self.open_window(id, Win::Mount(v));
    }

    /// La monture apprivoisee du joueur, s'il est en selle (la touche d'inventaire ouvre alors son harnachement).
    pub(crate) fn ridden_steed(&self, id: u32) -> Option<u32> {
        let v = self.clients.get(&id)?.riding?;
        self.mobs.iter().find(|m| m.id == v && (mk::equine(m.kind) || mk::omugai_kind(m.kind)) && tamed(m)).map(|m| m.id)
    }

    /// Le cavalier lache la touche de saut (AbstractHorse.onPlayerJump, handleStartJump) : un equide selle et
    /// apprivoise saute des qu'il touche le sol, d'autant plus haut que le saut a ete prepare (0,4 + 0,4 x
    /// preparation / 90, pleine force a 90), et se cabre en partant ; le rakuda prend son elan s'il est debout, au
    /// sol, et que le dernier remonte a 55 ticks (Camel.onPlayerJump).
    pub(crate) fn ride_jump(&mut self, id: u32, power: u8) {
        let Some(v) = self.clients.get(&id).and_then(|c| c.riding) else { return };
        // L'omugai : la touche de saut prepare sa ruee (voir `omugai`).
        if self.omugai_dash(id, power) {
            return;
        }
        let saddle = saddled(&self.world, v);
        let Some(m) = self.mobs.iter_mut().find(|m| m.id == v && mk::equine(m.kind)) else { return };
        let driver = matches!(m.ride.seats.first(), Some(crate::bateau::Seat::Player(p)) if *p == id);
        if !saddle || !tamed(m) || !driver {
            return;
        }
        if mk::camel_kind(m.kind) && (m.steed.dash > 0 || !m.on_ground || settled(m)) {
            return;
        }
        let power = power.min(100) as f64;
        m.steed.jump = if power >= 90.0 { 1.0 } else { 0.4 + 0.4 * power / 90.0 };
        if power > 0.0 && mk::rears(m.kind) {
            m.steed.slide = true;
            m.steed.rear = 20;
            m.steed.eat = 0;
        }
    }

    /// Clic droit du daikon au bout d'un baton en menant un sanglier selle (du reishi, un yōgan-gani) : il s'emballe 140
    /// a 980 ticks, s'il ne l'est deja, et le baton s'use de 7 crans (d'un cran pour le reishi ; use jusqu'au bout, il
    /// redevient une canne). Vrai s'il s'emballe.
    pub(crate) fn stick_boost(&mut self, id: u32) -> bool {
        let Some(v) = self.clients.get(&id).and_then(|c| c.riding) else { return false };
        if !saddled(&self.world, v) {
            return false;
        }
        let total = self.rng.range(140, 981);
        let Some(m) = self.mobs.iter_mut().find(|m| m.id == v && mk::stick_steed(m.kind)) else { return false };
        let (stick, crans) = (stick_of(m.kind), if m.kind == mk::YOGAN_GANI { 1 } else { 7 });
        let driver = matches!(m.ride.seats.first(), Some(crate::bateau::Seat::Player(p)) if *p == id);
        let held = self.clients.get(&id).and_then(|c| c.held());
        if !driver || m.steed.boost.is_some() || held != Some(stick) {
            return false;
        }
        m.steed.boost = Some((0, total));
        let rolls: Vec<f64> = (0..crans).map(|_| self.rng.d()).collect();
        let Some(c) = self.clients.get_mut(&id) else { return true };
        if c.mode != shared::rules::CREATIVE {
            if let Some(st) = c.inv[c.sel].as_mut().filter(|st| st.id == stick) {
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
            let hp = c.riding.and_then(|v| self.mobs.iter().find(|m| m.id == v && (mk::equine(m.kind) || mk::stick_steed(m.kind) || mk::omugai_kind(m.kind)))).map(|m| [m.hp.max(0.0) as f32, m.max_hp() as f32]);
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

    /// Le petit de deux equides : son espece, ses qualites, sa robe. Le rakuda nait avec celles de son espece
    /// (Camel.getBreedOffspring) ; la kamoshika tire sa force jusqu'a la plus forte de ses parents, plus un 3 fois sur
    /// 100, et prend la toison de l'un d'eux.
    pub(crate) fn foal(&mut self, a: usize, b: usize) -> (shared::mobs::Espece, Steed, u8) {
        let (ka, kb) = (self.mobs[a].kind, self.mobs[b].kind);
        let kind = mk::offspring(ka, kb);
        if mk::camel_kind(kind) {
            return (kind, Steed::new(mk::steed_stats(kind, || 0.0), 0), 0);
        }
        let (sa, sb) = (self.mobs[a].steed.stats, self.mobs[b].steed.stats);
        let mut stats = [0.0; 3];
        for (k, stat) in stats.iter_mut().enumerate() {
            let rolls = [self.rng.d(), self.rng.d(), self.rng.d()];
            *stat = offspring_stat(sa[k], sb[k], mk::STEED_MIN[k], mk::STEED_MAX[k], rolls);
        }
        if kind == mk::KAMOSHIKA {
            let top = self.mobs[a].steed.strength.max(self.mobs[b].steed.strength).max(1);
            let strength = self.rng.range(0, top as i32) as u8 + 1 + self.rng.chance(0.03) as u8;
            let variant = if self.rng.chance(0.5) { self.mobs[a].pet.variant } else { self.mobs[b].pet.variant };
            return (kind, Steed::new(stats, strength.min(5)), variant);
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
        (kind, Steed::new(stats, 0), variant)
    }
}

impl crate::tour::Tour<'_> {
    /// Un tick de monture, avant ses buts ordinaires : cabrage, broutage, soin, elan du sanglier, posture du rakuda ;
    /// l'equide sauvage monte court en tous sens et finit par faire confiance ou desarconner ; la kamoshika vise ;
    /// le cavalier qui tient les renes.
    pub(super) fn steed_step(&mut self, m: &mut Mob, rider: Option<&Rider>, scene: &compagnons::Scene, speed: f64, acts: &mut Vec<Act>) -> Lead {
        let equine = mk::equine(m.kind);
        let s = &mut m.steed;
        s.rear = (s.rear - 1).max(0);
        if s.rear == 0 {
            s.slide = false;
        }
        s.dash = (s.dash - 1).max(0);
        s.pose = s.pose.saturating_add(1);
        if equine && self.rng.range(0, 900) == 0 && m.hp < m.max_hp() {
            m.hp = (m.hp + 1.0).min(m.max_hp());
        }
        let saddle = saddled(&self.srv.world, m.id);
        let tame = tamed(m);
        let controlled = rider.is_some_and(|r| if equine { tame && saddle } else { saddle && r.stick });
        // Il broute (une chance sur 300 par tick, sur l'herbe, sans cavalier), 50 ticks durant.
        let carried = !m.ride.seats.is_empty();
        let s = &mut m.steed;
        if mk::grazes(m.kind) && s.eat == 0 && !carried && self.rng.range(0, 300) == 0 && self.srv.world.get(cell(m.pos - Vec3::Y * 0.5)).is_some_and(|x| x.0 == GRASS) {
            s.eat = 1;
        }
        if s.eat > 0 {
            s.eat += 1;
            if s.eat > 50 || carried {
                s.eat = 0;
            }
        }
        // Montee par une creature (l'oni sur son kusare-uma, le samourai squelette sur son hone-uma) : elle va ou la
        // mene son cavalier, a sa propre vitesse (Mob.getControllingPassenger, getNavigation).
        if matches!(m.ride.seats.first(), Some(crate::bateau::Seat::Mob(_))) {
            let s = &mut m.steed;
            s.crazy = None;
            if s.rear > 0 {
                return Lead::Still;
            }
            let pace = walk_speed(m);
            return match m.steed.led.take() {
                Some((w, f)) => Lead::Aim(w * pace, f.unwrap_or(Vec3::ZERO)),
                None => Lead::Still,
            };
        }
        if mk::camel_kind(m.kind) {
            self.camel_pose(m, rider.filter(|_| controlled));
        }
        let s = &mut m.steed;
        if controlled {
            let r = rider.expect("cavalier");
            if let Some((t, total)) = s.boost {
                s.boost = (t + 1 <= total).then_some((t + 1, total));
            }
            s.crazy = None;
            s.entrain = r.eperons - 1.0;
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
            let want = Vec3::new(to.x - m.pos.x, 0.0, to.z - m.pos.z).normalize_or_zero() * speed * mk::pace(1.2);
            if self.rng.range(0, 50) == 0 {
                let max = mk::max_temper(m.kind);
                if s.temper > 0 && self.rng.range(0, max) < s.temper {
                    // Il fait confiance a son cavalier.
                    m.pet.owner = Some(r.key.clone());
                    s.crazy = None;
                    let text = match m.kind {
                        mk::UMA => "L'uma vous fait confiance",
                        mk::ROBA => "La roba vous fait confiance",
                        mk::KAMOSHIKA => "La kamoshika vous fait confiance",
                        mk::KUSARE_UMA => "Le kusare-uma vous fait confiance",
                        mk::HONE_UMA => "Le hone-uma vous fait confiance",
                        _ => "Le raba vous fait confiance",
                    };
                    self.info(r.id, text);
                    let id = r.id;
                    self.plus(move |s| s.emaki_due.push((id, shared::emaki::ev::TAMED)));
                    return Lead::Free;
                }
                s.temper = (s.temper + 5).min(max);
                s.crazy = None;
                s.rear = 20;
                acts.push(Act::Eject(m.id));
                return Lead::Still;
            }
            return Lead::Crazy(want);
        }
        s.crazy = None;
        if s.eat > 0 || s.rear > 0 || settled(m) {
            return Lead::Still;
        }
        // En caravane, elle ne crache pas (le but de la caravane passe avant celui du tir).
        if m.kind == mk::KAMOSHIKA && !m.leash.trailing {
            if let Some(lead) = self.llama_aim(m, scene, speed, acts) {
                return lead;
            }
        }
        Lead::Free
    }

    /// La posture du rakuda (Camel, CamelAi.RandomSitting) : frappe ou dans l'eau, il se leve d'un coup ; mene, il se
    /// leve quand son conducteur pousse en avant ; sinon, au sol, apres 20 s dans sa posture, il s'assied ou se leve
    /// de lui-meme de temps en temps (il ne s'assied pas en fuyant).
    fn camel_pose(&mut self, m: &mut Mob, driver: Option<&Rider>) {
        let wet = self.srv.world.get(cell(m.pos + Vec3::Y * 0.2)).is_some_and(|(b, _)| b == WATER);
        let s = &mut m.steed;
        if s.sit && (wet || m.panic > 0.0) {
            s.sit = false;
            s.pose = mk::STAND_UP;
            return;
        }
        if let Some(r) = driver {
            if s.sit && s.pose >= mk::SIT_DOWN && r.keys & shared::proto::steer::FORWARD != 0 {
                s.sit = false;
                s.pose = 0;
            }
            return;
        }
        if !m.on_ground || wet || s.pose < mk::SIT_MIN {
            return;
        }
        if s.sit {
            if self.rng.range(0, 80) == 0 {
                s.sit = false;
                s.pose = 0;
            }
        } else if m.panic <= 0.0 && self.rng.range(0, 320) == 0 {
            s.sit = true;
            s.pose = 0;
        }
    }

    /// La kamoshika vise (LlamaHurtByTargetGoal, LlamaAttackWolfGoal, RangedAttackGoal) : qui l'a frappee, sinon un
    /// okami sauvage a 10 blocs (un essai sur 16 par tick). Elle approche a 1,25 tant qu'elle est a plus de 20 blocs
    /// ou ne voit pas sa cible depuis 5 ticks, la regarde, crache 40 ticks apres l'avoir prise pour cible puis toutes
    /// les 40 ticks ; une vengeance s'arrete au premier crachat.
    fn llama_aim(&mut self, m: &mut Mob, scene: &compagnons::Scene, speed: f64, acts: &mut Vec<Act>) -> Option<Lead> {
        use compagnons::Foe;
        let s = &mut m.steed;
        if s.foe.is_none() && self.rng.range(0, 16) == 0 {
            s.foe = scene
                .bodies
                .iter()
                .filter(|b| b.kind == mk::OKAMI && !b.tame && b.pos.distance(m.pos) <= 10.0)
                .min_by(|a, b| a.pos.distance(m.pos).total_cmp(&b.pos.distance(m.pos)))
                .map(|b| (Foe::Mob(b.id), false));
        }
        let (foe, revenge) = s.foe?;
        let reach = if revenge { mk::follow_range(mk::KAMOSHIKA) } else { 10.0 };
        let target = match foe {
            Foe::Player(p) => scene.poses.get(&p).map(|x| (x.0, 1.8)),
            Foe::Mob(o) => scene.body(o).filter(|b| revenge || !b.tame).map(|b| (b.pos, b.h)),
        };
        let Some((at, th)) = target.filter(|(at, _)| at.distance(m.pos) <= reach) else {
            (s.foe, s.spit, s.seen) = (None, -1, 0);
            return None;
        };
        let (_, h) = mk::size(mk::KAMOSHIKA);
        let eye = m.pos + Vec3::Y * h * 0.85;
        let sees = shared::path::sees(&self.srv.world, eye, at + Vec3::Y * th * 0.85);
        s.seen = if sees { s.seen + 1 } else { 0 };
        let flat = Vec3::new(at.x - m.pos.x, 0.0, at.z - m.pos.z);
        let dir = flat.normalize_or_zero();
        let near = at.distance(m.pos) <= SPIT_RANGE && s.seen >= 5;
        let want = if near { Vec3::ZERO } else { dir * speed * mk::pace(1.25) };
        s.spit -= 1;
        if s.spit == 0 {
            if sees {
                // Le crachat part devant elle, sous ses yeux, vers le tiers de la hauteur de sa cible, releve de 0,2
                // par bloc (Llama.spit, LlamaSpit).
                let from = m.pos + dir * (2.0 * mk::size(mk::KAMOSHIKA).0 + 1.0) * 0.5 + Vec3::Y * (h * 0.85 - 0.1);
                let mut aim = Vec3::new(at.x - from.x, at.y + th / 3.0 - from.y, at.z - from.z);
                aim.y += (aim.x * aim.x + aim.z * aim.z).sqrt() * 0.1;
                let w = 0.0172275 * SPIT_SPREAD;
                let noise = Vec3::new(self.rng.d() - self.rng.d(), self.rng.d() - self.rng.d(), self.rng.d() - self.rng.d()) * w;
                acts.push(Act::Spit(from, (aim.normalize_or_zero() + noise) * SPIT_SPEED, m.id));
                acts.push(Act::Send(ServerMsg::Sound { pos: cell(m.pos), kind: shared::proto::sound::BETE, pitch: shared::proto::sound::BETE_KAMOSHIKA_CRACHE }));
                s.spit = 40;
                if revenge {
                    (s.foe, s.spit, s.seen) = (None, -1, 0);
                }
            }
        } else if s.spit < 0 {
            s.spit = 40;
        }
        Some(Lead::Aim(want, dir))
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

    fn hold(srv: &mut Server, item: shared::items::Id, n: u8) {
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
        assert_eq!(fall_damage(mk::UMA, 6.0, 1.0), 0.0);
        assert_eq!(fall_damage(mk::UMA, 10.0, 1.0), 2.0);
        assert_eq!(fall_damage(mk::PIG, 5.0, 1.0), 2.0);
        // Sur la botte de wara, un cinquieme.
        assert_eq!(fall_damage(mk::UMA, 26.0, fall_modifier(WARA)), 2.0);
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
        assert!(bucked >= 1 && m.steed.temper == (bucked * 5).min(mk::max_temper(mk::UMA)));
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
        // Un petit grandit a son heure : manger ne le presse pas.
        let foal = srv.next_drop;
        srv.spawn_mob(mk::UMA, Vec3::new(-3.5, 300.0, 0.5), -100.0, 20.0);
        hold(&mut srv, items::APPLE, 1);
        srv.interact(1, foal);
        assert_eq!(mob(&srv, foal).age, -100.0);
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
        // Le saut a pleine preparation : un cheval ordinaire passe un metre, sous la vraie pesanteur.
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
        assert!((0.9..1.5).contains(&(top - y0)), "hauteur du saut : {}", top - y0);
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
        hold(&mut srv, CHEST as shared::items::Id, 1);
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
        assert_eq!((srv.tombes(CHEST as shared::items::Id), srv.tombes(items::APPLE)), (1, 7));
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
        srv.mettre_bas();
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

    fn spawn(srv: &mut Server, kind: shared::mobs::Espece, at: Vec3) -> u32 {
        let id = srv.next_drop;
        srv.spawn_mob(kind, at, 0.0, mk::max_hp(kind));
        id
    }

    fn spits(rx: &mpsc::Receiver<ServerMsg>) -> usize {
        rx.try_iter().filter(|m| matches!(m, ServerMsg::ProjSpawn { kind: SPIT, .. })).count()
    }

    #[test]
    fn kamoshika_spits_once_at_whoever_hits_her() {
        let (mut srv, rx) = meadow();
        let v = spawn(&mut srv, mk::KAMOSHIKA, Vec3::new(3.5, 300.0, 0.5));
        let m = mob(&srv, v);
        assert!((1..=5).contains(&m.steed.strength) && (15.0..=30.0).contains(&m.hp));
        assert_eq!((m.steed.stats[1], m.steed.stats[2]), (0.175, 0.5));
        assert!((m.pet.variant as u8) < mk::FLEECES);
        // Frappee : elle vise, et crache 40 ticks plus tard, une seule fois.
        srv.steed_struck(v, compagnons::Foe::Player(1));
        let hp0 = srv.clients[&1].hp;
        for _ in 0..120 {
            run(&mut srv, 1);
            srv.tick_projs();
        }
        assert_eq!(spits(&rx), 1);
        assert!(mob(&srv, v).steed.foe.is_none(), "la vengeance s'arrete au premier crachat");
        assert_eq!(srv.clients[&1].hp, hp0 - 1.0, "le crachat blesse de 1");
        // Un createur ne se fait pas cracher dessus.
        srv.clients.get_mut(&1).unwrap().mode = shared::rules::CREATIVE;
        srv.steed_struck(v, compagnons::Foe::Player(1));
        assert!(mob(&srv, v).steed.foe.is_none());
    }

    #[test]
    fn kamoshika_spits_at_wild_okami() {
        let (mut srv, rx) = meadow();
        let v = spawn(&mut srv, mk::KAMOSHIKA, Vec3::new(10.5, 300.0, 10.5));
        let wolf = spawn(&mut srv, mk::OKAMI, Vec3::new(14.5, 300.0, 10.5));
        srv.clients.get_mut(&1).unwrap().pos = [-30.0, 300.0, -30.0];
        let hp0 = mob(&srv, wolf).hp;
        for _ in 0..300 {
            run(&mut srv, 1);
            srv.tick_projs();
        }
        assert!(spits(&rx) >= 2, "elle crache tant que l'okami sauvage reste a 10 blocs");
        assert!(srv.mobs.iter().find(|m| m.id == wolf).is_none_or(|m| m.hp < hp0));
        // Un okami apprivoise ne l'interesse pas.
        let (mut srv, rx) = meadow();
        let v2 = spawn(&mut srv, mk::KAMOSHIKA, Vec3::new(10.5, 300.0, 10.5));
        let pet = spawn(&mut srv, mk::OKAMI, Vec3::new(14.5, 300.0, 10.5));
        srv.mobs.iter_mut().find(|m| m.id == pet).unwrap().pet.owner = Some("cle".into());
        srv.mobs.iter_mut().find(|m| m.id == pet).unwrap().pet.sitting = true;
        srv.clients.get_mut(&1).unwrap().pos = [-30.0, 300.0, -30.0];
        for _ in 0..200 {
            run(&mut srv, 1);
            srv.tick_projs();
        }
        assert_eq!(spits(&rx), 0);
        assert!(mob(&srv, v2).steed.foe.is_none() && v != 0);
    }

    #[test]
    fn kamoshika_pack_follows_her_strength() {
        let (mut srv, rx) = meadow();
        let v = spawn(&mut srv, mk::KAMOSHIKA, Vec3::new(2.5, 300.0, 0.5));
        {
            let m = srv.mobs.iter_mut().find(|m| m.id == v).unwrap();
            m.pet.owner = Some(owner_key(&srv.clients[&1].account));
            m.steed.strength = 3;
        }
        // Pas de selle : on la monte, sans la seller.
        hold(&mut srv, items::SADDLE, 1);
        srv.interact(1, v);
        assert!(!saddled(&srv.world, v) && srv.clients[&1].riding == Some(v));
        srv.set_ride(1, None);
        srv.clients.get_mut(&1).unwrap().pos = [0.5, 300.0, 0.5];
        // La malle : trois cases par point de force.
        hold(&mut srv, CHEST as shared::items::Id, 1);
        srv.interact(1, v);
        assert!(mob(&srv, v).steed.chest);
        assert_eq!(srv.world.cargo[&v].len(), 2 + 9);
        assert!(!gear_accepts(mk::KAMOSHIKA, SADDLE_SLOT, items::SADDLE) && gear_accepts(mk::KAMOSHIKA, 5, items::APPLE));
        srv.clients.get_mut(&1).unwrap().sneaking = true;
        srv.interact(1, v);
        assert!(rx.try_iter().any(|m| matches!(m, ServerMsg::Window { kind: shared::proto::WindowKind::Llama, .. })));
        // Sauvegardee : sa force et sa malle reviennent.
        srv.world.cargo.get_mut(&v).unwrap()[10] = Some(Stack::new(items::APPLE, 3));
        let save = srv.mob_saves().into_iter().find(|s| s.kind == mk::KAMOSHIKA).unwrap();
        let mut back = Server::new(7, None);
        back.world.ensure((0, 0));
        let id = back.next_drop;
        back.restore_mob(save);
        let m = back.mobs.iter().find(|m| m.id == id).unwrap();
        assert!(m.steed.strength == 3 && m.steed.chest);
        assert_eq!(back.world.cargo[&id].len(), 11);
        assert_eq!(back.world.cargo[&id][10], Some(Stack::new(items::APPLE, 3)));
    }

    #[test]
    fn kamoshika_eats_wara_and_breeds() {
        let (mut srv, _rx) = meadow();
        let a = spawn(&mut srv, mk::KAMOSHIKA, Vec3::new(2.5, 300.0, 0.5));
        let b = spawn(&mut srv, mk::KAMOSHIKA, Vec3::new(3.5, 300.0, 0.5));
        // Sauvage : le riz donne 3 de confiance, la botte de wara 6 ; elle plafonne a 30.
        hold(&mut srv, items::WHEAT_ITEM, 1);
        srv.interact(1, a);
        assert_eq!(mob(&srv, a).steed.temper, 3);
        hold(&mut srv, WARA as shared::items::Id, 9);
        for _ in 0..6 {
            srv.interact(1, a);
        }
        assert_eq!(mob(&srv, a).steed.temper, 30);
        // Apprivoisees, la wara les met en amour ; le petit tient sa force de ses parents.
        for (id, strength, fleece) in [(a, 2, 1), (b, 4, 3)] {
            let m = srv.mobs.iter_mut().find(|m| m.id == id).unwrap();
            m.pet.owner = Some("cle".into());
            m.hp = m.max_hp();
            m.steed.strength = strength;
            m.pet.variant = fleece;
        }
        hold(&mut srv, WARA as shared::items::Id, 2);
        srv.interact(1, a);
        srv.interact(1, b);
        assert!(mob(&srv, a).love > 0.0 && mob(&srv, b).love > 0.0);
        for _ in 0..4 {
            srv.breed_cycle();
        }
        srv.mettre_bas();
        let baby = srv.mobs.iter().find(|m| m.kind == mk::KAMOSHIKA && m.age < 0.0).expect("un petit");
        assert!((1..=5).contains(&baby.steed.strength));
        assert!(matches!(baby.pet.variant, 1 | 3));
        // Elle ne broute pas, ne se mene pas.
        assert!(!mk::grazes(mk::KAMOSHIKA) && !mk::saddleable(mk::KAMOSHIKA));
    }

    #[test]
    fn rakuda_carries_two_and_dashes() {
        let (mut srv, _rx) = meadow();
        let v = spawn(&mut srv, mk::RAKUDA, Vec3::new(2.5, 300.0, 0.5));
        assert_eq!(mob(&srv, v).hp, 32.0);
        assert!(tamed(mob(&srv, v)));
        hold(&mut srv, items::SADDLE, 1);
        srv.interact(1, v);
        assert!(saddled(&srv.world, v));
        srv.clients.get_mut(&1).unwrap().inv[0] = None;
        srv.interact(1, v);
        assert_eq!(srv.clients[&1].riding, Some(v));
        // Un second joueur prend la place de derriere.
        let (tx, _rx2) = mpsc::channel();
        let mut c = Client::new(tx, [3.5, 300.0, 1.5]);
        c.ready = true;
        srv.clients.insert(2, c);
        srv.interact(2, v);
        assert_eq!(srv.clients[&2].riding, Some(v));
        assert_eq!(mob(&srv, v).ride.seats.len(), 2);
        let front = mk::seat_offset(mk::RAKUDA, 0.0, 0, 2, true, false);
        let back = mk::seat_offset(mk::RAKUDA, 0.0, 1, 2, true, false);
        assert!(front[2] > 0.4 && back[2] < -0.6 && front[1] == 1.4);
        // Ramene au sud du pre, tourne vers le nord, debout.
        let south = |srv: &mut Server| {
            let m = srv.mobs.iter_mut().find(|m| m.id == v).unwrap();
            (m.pos, m.vel, m.yaw) = (Vec3::new(2.5, 300.0, -36.5), Vec3::ZERO, 0.0);
            (m.steed.sit, m.steed.pose) = (false, mk::SIT_MIN);
        };
        south(&mut srv);
        srv.clients.get_mut(&1).unwrap().yaw = 0.0;
        run(&mut srv, 10);
        // L'elan : 8 x 0,09 = 0,72 metre par tick en avant (cinquante-deux kilometres a l'heure) ; 55 ticks avant le suivant.
        let z0 = mob(&srv, v).pos.z;
        srv.ride_jump(1, 100);
        run(&mut srv, 30);
        let dashed = mob(&srv, v).pos.z - z0;
        assert!((3.0..8.0).contains(&dashed), "l'elan porte loin : {dashed}");
        srv.ride_jump(1, 100);
        assert_eq!(mob(&srv, v).steed.jump, 0.0, "il reprend son souffle");
        // Le passager ne mene pas.
        srv.ride_jump(2, 100);
        assert_eq!(mob(&srv, v).steed.jump, 0.0);
        // Au pas, il va a 0,09 / 0,454 = 0,2 bloc par tick ; en courant, 0,19 / 0,454.
        run(&mut srv, 60);
        south(&mut srv);
        srv.clients.get_mut(&1).unwrap().steer = shared::proto::steer::FORWARD;
        run(&mut srv, 40);
        let z1 = mob(&srv, v).pos.z;
        run(&mut srv, 20);
        let walk = mob(&srv, v).pos.z - z1;
        assert!((walk - 3.96).abs() < 0.4, "au pas : {walk}");
        south(&mut srv);
        srv.clients.get_mut(&1).unwrap().steer = shared::proto::steer::FORWARD | shared::proto::steer::SPRINT;
        run(&mut srv, 40);
        let z2 = mob(&srv, v).pos.z;
        run(&mut srv, 20);
        let gallop = mob(&srv, v).pos.z - z2;
        assert!((gallop - 8.37).abs() < 0.6, "au galop : {gallop}");
    }

    #[test]
    fn rakuda_sits_down_and_stands_up() {
        let (mut srv, rx) = meadow();
        let v = spawn(&mut srv, mk::RAKUDA, Vec3::new(2.5, 300.0, 0.5));
        srv.clients.get_mut(&1).unwrap().pos = [-20.0, 300.0, -20.0];
        // Seul, il finit par s'asseoir (20 s au moins debout).
        let mut sat = None;
        for t in 0..20_000 {
            run(&mut srv, 1);
            if mob(&srv, v).steed.sit {
                sat = Some(t);
                break;
            }
        }
        assert!(sat.is_some_and(|t| t >= mk::SIT_MIN as usize - mk::STAND_UP as usize));
        assert!(rx.try_iter().any(|m| matches!(m, ServerMsg::MobState { id, state, .. } if id == v && state as i16 & mk::steed::SIT != 0)));
        assert_eq!(mk::seat_drop(mk::RAKUDA, mk::steed::SIT), 1.23);
        // Assis, il ne bouge pas ; frappe, il se leve d'un coup.
        let p = mob(&srv, v).pos;
        run(&mut srv, 30);
        assert!(Vec3::new(mob(&srv, v).pos.x - p.x, 0.0, mob(&srv, v).pos.z - p.z).length() < 0.01);
        srv.steed_struck(v, compagnons::Foe::Player(1));
        assert!(!mob(&srv, v).steed.sit && !settled(mob(&srv, v)));
        // Selle et monte, assis : il se leve quand son conducteur pousse en avant, une fois assis pour de bon.
        {
            let m = srv.mobs.iter_mut().find(|m| m.id == v).unwrap();
            m.steed.sit = true;
            m.steed.pose = 0;
        }
        srv.world.cargo.insert(v, vec![Some(Stack::new(items::SADDLE, 1))]);
        let at = mob(&srv, v).pos;
        srv.clients.get_mut(&1).unwrap().pos = (at + Vec3::X * 1.5).to_array();
        srv.interact(1, v);
        assert_eq!(srv.clients[&1].riding, Some(v));
        srv.clients.get_mut(&1).unwrap().steer = shared::proto::steer::FORWARD;
        run(&mut srv, 20);
        assert!(mob(&srv, v).steed.sit, "il finit de s'asseoir");
        run(&mut srv, 25);
        assert!(!mob(&srv, v).steed.sit && settled(mob(&srv, v)), "il se releve");
        let p = mob(&srv, v).pos;
        run(&mut srv, 60);
        assert!(mob(&srv, v).pos.z - p.z > 2.0, "debout, il avance");
        // Le cactus le soigne et le met en amour ; il ne se cabre jamais.
        srv.set_ride(1, None);
        srv.mobs.iter_mut().find(|m| m.id == v).unwrap().hp = 20.0;
        let at = mob(&srv, v).pos;
        srv.clients.get_mut(&1).unwrap().pos = (at + Vec3::X * 2.0).to_array();
        hold(&mut srv, CACTUS as shared::items::Id, 2);
        srv.interact(1, v);
        assert_eq!(mob(&srv, v).hp, 22.0);
        assert!(mob(&srv, v).love > 0.0);
        srv.make_mad(v);
        assert_eq!(mob(&srv, v).steed.rear, 0);
    }

    #[test]
    fn wara_feeds_equines_and_softens_falls() {
        let (mut srv, _rx) = meadow();
        let v = uma(&mut srv, Vec3::new(2.5, 300.0, 0.5));
        srv.mobs.iter_mut().find(|m| m.id == v).unwrap().pet.owner = Some("cle".into());
        let max = mob(&srv, v).max_hp();
        srv.mobs.iter_mut().find(|m| m.id == v).unwrap().hp = 1.0;
        hold(&mut srv, WARA as shared::items::Id, 1);
        srv.interact(1, v);
        assert_eq!(mob(&srv, v).hp, (1.0 + 20.0f64).min(max));
        assert_eq!(fall_modifier(WARA), 0.2);
        assert!(shared::modeles::demande(WARA as shared::items::Id, shared::items::WHEAT_ITEM));
        // Elle se couche comme un tronc : ses bouts vers l'axe.
        use shared::blocks::{t, tile};
        let x = shared::woods::axis_meta([1, 0, 0]);
        assert_eq!((tile(WARA, x, 0), tile(WARA, x, 2), tile(WARA, 0, 2)), (t::WARA_TOP, t::WARA_SIDE, t::WARA_TOP));
    }

    /// Les montures mortes-vivantes aux chiffres de Minecraft : vie, vitesse, saut ; ni petits ni amour ; Chatiment.
    #[test]
    fn undead_steeds_follow_minecraft() {
        let mut rng = Rng::new(5);
        for _ in 0..200 {
            let h = mk::steed_stats(mk::HONE_UMA, || rng.d());
            assert!(h[0] == 15.0 && h[1] == 0.2 && (0.4..=1.0).contains(&h[2]));
            let z = mk::steed_stats(mk::KUSARE_UMA, || rng.d());
            assert!(z[0] == 25.0 && (9.0 / 42.16..=12.0 / 42.16).contains(&z[1]) && (0.5..=0.7 + 1e-9).contains(&z[2]));
        }
        assert!(!mk::mates(mk::HONE_UMA, mk::HONE_UMA) && !mk::mates(mk::KUSARE_UMA, mk::KUSARE_UMA));
        assert!(crate::undead(mk::HONE_UMA) && crate::undead(mk::KUSARE_UMA));
        assert!(mk::food(mk::KUSARE_UMA, BENITENGU as shared::items::Id) && !mk::food(mk::KUSARE_UMA, items::WHEAT_ITEM));
        assert!(gear_accepts(mk::KUSARE_UMA, ARMOR_SLOT, items::BAJO_IRON) && gear_accepts(mk::HONE_UMA, SADDLE_SLOT, items::SADDLE));
        assert_eq!(mk::charge_speed(mk::KUSARE_UMA), 1.4);
    }

    /// Le hone-uma sauvage ne se laisse pas monter ; apprivoise (sans maitre), il se monte.
    #[test]
    fn wild_hone_uma_refuses_riders() {
        let (mut srv, _rx) = meadow();
        let h = spawn(&mut srv, mk::HONE_UMA, Vec3::new(2.5, 300.0, 0.5));
        srv.interact(1, h);
        assert_eq!(srv.clients[&1].riding, None);
        srv.mobs.iter_mut().find(|m| m.id == h).unwrap().pet.owner = Some(NO_MASTER.to_string());
        srv.interact(1, h);
        assert_eq!(srv.clients[&1].riding, Some(h));
    }

    /// Le kusare-uma brule au grand jour, sauf sous un bajo ; touche, il ne s'en va plus.
    #[test]
    fn kusare_uma_burns_without_bajo() {
        let (mut srv, _rx) = meadow();
        srv.time = 0.25;
        let bare = spawn(&mut srv, mk::KUSARE_UMA, Vec3::new(10.5, 300.0, 0.5));
        let clad = spawn(&mut srv, mk::KUSARE_UMA, Vec3::new(-10.5, 300.0, 0.5));
        srv.world.cargo.insert(clad, vec![None, Some(Stack::new(items::BAJO_IRON, 1))]);
        assert!(fleeting(mob(&srv, bare)));
        let mut burnt = false;
        for _ in 0..300 {
            run(&mut srv, 1);
            burnt |= mob(&srv, bare).fire > 0;
            assert_eq!(mob(&srv, clad).fire, 0, "le bajo l'abrite");
        }
        assert!(burnt);
        hold(&mut srv, items::STICK, 1);
        srv.interact(1, clad);
        assert!(!fleeting(mob(&srv, clad)), "touche, il reste");
    }

    /// L'oni ne sur son kusare-uma tient un hoko de fer, mene sa monture vers sa cible et la charge.
    #[test]
    fn oni_jockey_charges_with_his_hoko() {
        let (mut srv, _rx) = meadow();
        srv.time = 0.75;
        let horse = spawn(&mut srv, mk::KUSARE_UMA, Vec3::new(0.5, 300.0, 14.5));
        srv.zombie_jockey(horse);
        let oni = srv.mobs.iter().find(|m| m.kind == mk::ZOMBIE).map(|m| m.id).expect("oni");
        assert_eq!(mob(&srv, oni).hand.map(|st| st.id), Some(items::HOKO_IRON));
        assert_eq!(mob(&srv, oni).seat, Some(horse));
        let start = mob(&srv, horse).pos;
        let hp = srv.clients[&1].hp;
        let mut charged = false;
        let mut closest = f64::MAX;
        for _ in 0..400 {
            srv.tick += 1;
            run(&mut srv, 1);
            charged |= mob(&srv, oni).spear.as_ref().is_some_and(|s| s.using);
            closest = closest.min(mob(&srv, horse).pos.distance(Vec3::from(srv.clients[&1].pos)));
            if srv.clients[&1].hp < hp {
                break;
            }
        }
        assert!(charged, "l'oni charge");
        assert!(mob(&srv, horse).pos.distance(start) > 3.0 && closest < 4.0, "sa monture fonce sur le joueur");
        assert!(srv.clients[&1].hp < hp, "le hoko blesse");
    }

    /// La foudre en piege : un joueur a 10 blocs, et quatre hone-uma surgissent, chacun monte d'un samourai
    /// squelette coiffe d'un kabuto de fer ; un piege oublie s'en va passe 18 000 ticks.
    #[test]
    fn thunder_trap_springs_four_riders() {
        let (mut srv, _rx) = meadow();
        srv.time = 0.75;
        srv.trap_horse(Vec3::new(30.5, 300.0, 0.5));
        let trap = srv.mobs.iter().find(|m| m.kind == mk::HONE_UMA).map(|m| m.id).expect("piege");
        run(&mut srv, 5);
        assert!(mob(&srv, trap).steed.trap.is_some(), "personne a 10 blocs");
        srv.clients.get_mut(&1).unwrap().pos = [24.5, 300.0, 0.5];
        run(&mut srv, 1);
        let horses: Vec<&Mob> = srv.mobs.iter().filter(|m| m.kind == mk::HONE_UMA).collect();
        assert_eq!(horses.len(), 4);
        assert!(horses.iter().all(|h| tamed(h) && h.steed.trap.is_none() && h.ride.seats.len() == 1));
        let riders: Vec<&Mob> = srv.mobs.iter().filter(|m| m.kind == mk::SKELETON).collect();
        assert_eq!(riders.len(), 4);
        assert!(riders.iter().all(|r| r.seat.is_some() && r.head.map(|st| st.id) == Some(items::armor_id(items::HEAD, 2)) && r.pet.kept));
        // Un autre piege, oublie la.
        srv.trap_horse(Vec3::new(-25.5, 300.0, 0.5));
        let old = srv.mobs.iter().find(|m| m.kind == mk::HONE_UMA && m.steed.trap.is_some()).map(|m| m.id).expect("piege");
        srv.mobs.iter_mut().find(|m| m.id == old).unwrap().steed.trap = Some(17_999);
        srv.clients.get_mut(&1).unwrap().pos = [0.5, 300.0, 0.5];
        run(&mut srv, 2);
        assert!(srv.mobs.iter().all(|m| m.id != old));
    }

    /// La difficulte locale : 0,75 x la difficulte au debut ; un quart de plus dans un monde vieux, et la pleine
    /// lune un quart encore.
    #[test]
    fn local_difficulty_grows_with_the_world() {
        let (mut srv, _rx) = meadow();
        srv.rules.difficulty = shared::rules::NORMAL;
        (srv.day, srv.time) = (0, 0.0);
        let here = Vec3::new(0.5, 70.0, 0.5);
        assert!((srv.local_difficulty_at(here) - 1.5).abs() < 1e-9);
        srv.rules.difficulty = shared::rules::HARD;
        srv.day = 100;
        assert!((srv.local_difficulty_at(here) - 3.0).abs() < 1e-9, "nouvelle lune");
        srv.day = 96;
        assert!((srv.local_difficulty_at(here) - 3.75).abs() < 1e-9, "pleine lune");
        // G24 : 50 heures passees dans ce chunk : la kegare pleine (+1 en difficile, +0,75 sinon).
        srv.world.inhabited.insert((0, 0), crate::world::INHABITED_MAX);
        assert!((srv.local_difficulty_at(here) - 6.75).abs() < 1e-9, "kegare {}", srv.local_difficulty_at(here));
        srv.rules.difficulty = shared::rules::NORMAL;
        assert!((srv.local_difficulty_at(here) - 2.0 * (0.75 + 0.25 + 0.75 + 0.25)).abs() < 1e-9);
        // Elle se garde avec le monde.
        let v = crate::world::pack_inhabited((-5, 1_000), 1234);
        assert_eq!(crate::world::unpack_inhabited(v), ((-5, 1_000), 1234));
    }
}
