//! Le sommeil, la mort et la reapparition, comme dans Minecraft 26.3 (ServerPlayer.startSleepInBed,
//! AbstractBedBlock, ServerLevel.updateSleepingPlayerList, CombatTracker, PlayerList.respawn) :
//! - le futon tient en deux cases, le pied et le chevet ; on s'y couche d'ou qu'on le touche, a trois blocs au
//!   plus (deux en hauteur), s'il n'est ni occupe ni encombre (un bloc plein juste au-dessus) ;
//! - le futon fixe le point de reapparition des qu'on s'y couche, de jour comme de nuit ; on ne dort que la
//!   nuit (du soir a l'aube) ou pendant l'orage, et jamais avec des monstres a moins de 8 blocs (5 en
//!   hauteur), sauf en creatif ;
//! - la natte goza (le lit de paille) fait passer la nuit sans fixer le point de reapparition, et se defait
//!   quand on la quitte ;
//! - au reveil, on se releve a cote du futon, la ou il y a la place (AbstractBedBlock.findStandUpPosition) ;
//! - couche, on attend cinq secondes ; quand assez de joueurs dorment (la regle `pourcentage_dormeurs`,
//!   100 % par defaut), la nuit passe : l'aube du lendemain, et l'averse avec ;
//! - un coup, ou se relever, reveille ;
//! - a la mort, le chat dit ce qui l'a causee ;
//! - on reapparait au futon s'il est encore la, sinon pres du point d'apparition du monde, a 10 blocs au
//!   plus (la regle `rayon_apparition`), sur un sol sur.
use super::*;

/// Cinq secondes couche avant que la nuit puisse passer.
pub const SLEEP_TICKS: u32 = 100;

/// Qui porte un coup : son nom, et son espece si c'est une creature (celle du pays : un hors-la-loi fantome n'est pas
/// le nobushi dont il a le comportement).
#[derive(Clone, Debug, PartialEq)]
pub struct Auteur {
    pub nom: String,
    pub espece: Option<shared::mobs::Espece>,
}

impl Auteur {
    pub fn joueur(nom: &str) -> Auteur {
        Auteur { nom: nom.to_string(), espece: None }
    }

    /// Une creature de cette espece, sans nom a elle.
    pub fn espece(e: shared::mobs::Espece) -> Auteur {
        Auteur { nom: mob_label(e), espece: Some(e) }
    }

    /// Cette creature-la : une creature nommee se nomme.
    pub(crate) fn creature(m: &crate::mobs::Mob) -> Auteur {
        Auteur { nom: m.name.clone().unwrap_or_else(|| mob_label(m.espece())), espece: Some(m.espece()) }
    }
}

/// Une blessure, telle que la retient le suivi des combats (CombatEntry) : le genre du degat, qui (creature ou
/// joueur) s'il y a quelqu'un, son arme nommee, la hauteur de chute d'alors, d'ou l'on tombait, les points, et le
/// nom de Minecraft du message s'il n'est pas celui du genre (`msg` : trident, fireball, sting, mace_smash...).
#[derive(Clone, Debug, Default)]
pub struct Cause {
    pub kind: blessure::Dmg,
    pub who: Option<String>,
    /// Son espece, si c'est une creature.
    pub espece: Option<shared::mobs::Espece>,
    /// L'arme nommee de qui a porte le coup.
    pub with: Option<String>,
    pub fall: f64,
    pub msg: Option<&'static str>,
    /// G24 : d'ou l'on tombait (`fell::*`), s'il y a lieu.
    pub place: Option<u8>,
    pub dmg: f64,
}

/// G24 : d'ou l'on tombe (FallLocation).
pub mod fell {
    pub const GENERIC: u8 = 0;
    pub const LADDER: u8 = 1;
    pub const VINES: u8 = 2;
    pub const WEEPING: u8 = 3;
    pub const TWISTING: u8 = 4;
    pub const SCAFFOLDING: u8 = 5;
    pub const OTHER: u8 = 6;
    pub const WATER: u8 = 7;

    /// Le genre de prise d'un bloc ou l'on grimpe (FallLocation.blockToFallLocation).
    pub fn of(b: shared::blocks::B) -> u8 {
        use shared::{blocks, yomi};
        match b {
            blocks::ROPE_LADDER => LADDER,
            blocks::TSUTA => VINES,
            yomi::SHIDARE | yomi::SHIDARE_PLANT => WEEPING,
            yomi::NEJIRE | yomi::NEJIRE_PLANT => TWISTING,
            shared::ashiba::ASHIBA => SCAFFOLDING,
            _ => OTHER,
        }
    }
}

/// G24 : le suivi des combats d'un joueur (CombatTracker) : ses blessures recentes, effacees apres 5 secondes
/// sans blessure (15 en combat, c'est-a-dire blesse par quelqu'un) ; qui l'a blesse en dernier (getKillCredit :
/// un joueur avant une creature, 5 secondes durant) ; et la prise ou il grimpait en dernier (lastClimbablePos),
/// oubliee quand il touche le sol.
#[derive(Clone, Debug, Default)]
pub struct Combat {
    pub entries: Vec<Cause>,
    pub last: u64,
    pub fight: bool,
    pub by_player: Option<(String, u64)>,
    pub by_mob: Option<(String, u64)>,
    pub climb: Option<u8>,
}

impl Combat {
    /// Oublie le combat passe s'il s'est tu assez longtemps (recheckStatus).
    pub fn recheck(&mut self, now: u64) {
        let reset = if self.fight { 300 } else { 100 };
        if !self.entries.is_empty() && now.saturating_sub(self.last) > reset {
            self.entries.clear();
            self.fight = false;
        }
    }

    /// Retient une blessure (recordDamage) ; `player` : elle vient d'un joueur.
    pub fn record(&mut self, cause: Cause, player: bool, now: u64) {
        self.recheck(now);
        if let Some(w) = cause.who.clone() {
            self.fight = true;
            if player {
                self.by_player = Some((w, now));
            } else {
                self.by_mob = Some((w, now));
            }
        }
        self.entries.push(cause);
        self.last = now;
    }

    /// Qui a droit a la mort (getKillCredit).
    pub fn credit(&self, now: u64) -> Option<&str> {
        fn fresh(c: &Option<(String, u64)>, now: u64) -> Option<&str> {
            c.as_ref().filter(|(_, at)| now.saturating_sub(*at) <= 100).map(|(w, _)| w.as_str())
        }
        fresh(&self.by_player, now).or_else(|| fresh(&self.by_mob, now))
    }

    /// La chute qui compte (getMostSignificantFall) : ce qui a fait tomber de plus haut (la blessure d'avant la
    /// chute, s'il y en a une), au-dela de 5 blocs ; sinon la plus forte blessure prise en grimpant, au-dela de 5
    /// points.
    fn worst_fall(&self) -> Option<&Cause> {
        let (mut best, mut alt) = (None, None);
        let (mut height, mut alt_dmg) = (0.0f64, 0.0f64);
        for (i, e) in self.entries.iter().enumerate() {
            let fake = e.kind == blessure::Dmg::Void;
            let dist = if fake { f64::MAX } else { e.fall };
            if (is_fall(e.kind) || fake) && dist > 0.0 && (best.is_none() || dist > height) {
                best = Some(if i > 0 { &self.entries[i - 1] } else { e });
                height = dist;
            }
            if e.place.is_some() && (alt.is_none() || e.dmg > alt_dmg) {
                alt = Some(e);
                alt_dmg = e.dmg;
            }
        }
        if height > 5.0 && best.is_some() {
            best
        } else {
            alt.filter(|_| alt_dmg > 5.0)
        }
    }
}

/// Les degats de chute (l'etiquette `is_fall` : chute, perle, pointe de concretion).
fn is_fall(kind: blessure::Dmg) -> bool {
    matches!(kind, blessure::Dmg::Fall | blessure::Dmg::Stalagmite)
}

/// Le nom d'une creature dans les messages de mort (voir `shared::mobs::label`).
pub fn mob_label(kind: shared::mobs::Espece) -> String {
    shared::mobs::label(kind)
}

/// Le nom de Minecraft du message d'un degat (`message_id` des damage_type).
fn msg_id(c: &Cause) -> &'static str {
    use blessure::Dmg;
    if let Some(m) = c.msg {
        return m;
    }
    match c.kind {
        Dmg::Attack => "mob",
        Dmg::Projectile => "arrow",
        Dmg::Explosion => "explosion",
        Dmg::Fall => "fall",
        Dmg::Lava => "lava",
        Dmg::InFire => "inFire",
        Dmg::OnFire => "onFire",
        Dmg::Drown => "drown",
        Dmg::Starve => "starve",
        Dmg::Magic if c.who.is_some() => "indirectMagic",
        Dmg::Magic => "magic",
        Dmg::Wither => "wither",
        Dmg::Void => "outOfWorld",
        Dmg::Thorns => "thorns",
        Dmg::FallingBlock => "fallingBlock",
        Dmg::Lightning => "lightningBolt",
        Dmg::Grele => "hail",
        Dmg::Cactus => "cactus",
        Dmg::Kokemomo => "sweetBerryBush",
        Dmg::Stalactite => "fallingStalactite",
        Dmg::Stalagmite => "stalagmite",
        Dmg::HotFloor => "hotFloor",
        Dmg::Sonic => "sonic_boom",
        Dmg::FlyIntoWall => "flyIntoWall",
        Dmg::Freeze => "freeze",
        Dmg::Chaleur => "earthHeat",
        Dmg::Canicule => "heatStroke",
        Dmg::Courant => "electrocution",
        Dmg::Soif => "thirst",
        Dmg::Altitude => "thinAir",
        Dmg::Border => "outsideBorder",
        Dmg::Generic => "generic",
        Dmg::InWall => "inWall",
        Dmg::Cramming => "cramming",
    }
}

/// Les messages de mort de Minecraft (`death.attack.*`), dits a notre facon. `form` : 0 le message seul (`n`,
/// et `w` pour qui a porte le coup), 1 la variante `.player` (`w` : qui a droit a la mort, la cause n'ayant pas
/// d'auteur), 2 la variante `.item` (`i` : l'arme nommee de `w`), 3 le tir que personne n'a tire (un lanceur, une salle
/// d'epreuve). None : ce message n'a pas cette variante.
fn say(id: &str, form: u8, n: &str, w: &str, i: &str) -> Option<String> {
    Some(match (id, form) {
        ("mob" | "player", 0) => format!("{w} terrasse {n}"),
        ("mob" | "player", 2) => format!("{w} terrasse {n} avec [{i}]"),
        ("arrow", 0) => format!("{w} abat {n} d'un tir"),
        ("arrow", 2) => format!("{w} abat {n} d'un tir de [{i}]"),
        ("arrow", 3) => format!("Un tir abat {n}"),
        ("trident", 3) => format!("Un yari perdu empale {n}"),
        ("fireball", 3) => format!("Une boule de feu grille {n}"),
        ("trident", 0) => format!("{w} empale {n}"),
        ("trident", 2) => format!("{w} empale {n} avec [{i}]"),
        ("thrown", 0) => format!("{w} roue {n} de coups"),
        ("thrown", 2) => format!("{w} roue {n} de coups avec [{i}]"),
        ("fireball", 0) => format!("{w} grille {n} d'une boule de feu"),
        ("fireball", 2) => format!("{w} grille {n} d'une boule de feu lancée avec [{i}]"),
        ("witherSkull", 0) => format!("Un crâne de {w} abat {n}"),
        ("witherSkull", 2) => format!("Un crâne tiré par {w} avec [{i}] abat {n}"),
        ("sting", 0) => format!("{n} meurt piqué"),
        ("sting", 1) => format!("{w} pique {n} à mort"),
        ("sting", 2) => format!("{w} pique {n} à mort avec [{i}]"),
        ("mace_smash", 0) => format!("{w} écrase {n}"),
        ("mace_smash", 2) => format!("{w} écrase {n} avec [{i}]"),
        ("spear", 0) => format!("{w} transperce {n}"),
        ("spear", 2) => format!("{w} transperce {n} avec [{i}]"),
        ("sonic_boom", 0) => format!("Un cri chargé d'onde pulvérise {n}"),
        ("sonic_boom", 1) => format!("Un cri chargé d'onde pulvérise {n} qui fuyait {w}"),
        ("sonic_boom", 2) => format!("Un cri chargé d'onde pulvérise {n} qui fuyait {w}, armé de [{i}]"),
        ("dragonBreath", 0) => format!("{n} rôtit dans le souffle du dragon"),
        ("dragonBreath", 1) => format!("{n} rôtit dans le souffle du dragon de {w}"),
        ("fireworks", 0) => format!("{n} part avec le hanabi"),
        ("fireworks", 1) => format!("{n} part avec le hanabi en combattant {w}"),
        ("fireworks", 2) => format!("{n} part avec un hanabi tiré de [{i}] par {w}"),
        ("explosion", 0) => format!("{n} explose"),
        ("explosion", 1) => format!("{w} fait sauter {n}"),
        ("explosion", 2) => format!("{w} fait sauter {n} avec [{i}]"),
        ("magic", 0) => format!("La magie emporte {n}"),
        ("magic", 1) => format!("La magie emporte {n} qui fuyait {w}"),
        ("indirectMagic", 0) => format!("{w} tue {n} par magie"),
        ("indirectMagic", 2) => format!("{w} tue {n} avec [{i}]"),
        ("thorns", 0) => format!("{n} meurt en voulant blesser {w}"),
        ("thorns", 2) => format!("[{i}] tue {n} qui voulait blesser {w}"),
        ("anvil", 0) => format!("Une enclume écrase {n}"),
        ("anvil", 1) => format!("Une enclume écrase {n} pendant son combat contre {w}"),
        ("fallingBlock", 0) => format!("Un bloc qui tombe écrase {n}"),
        ("fallingBlock", 1) => format!("Un bloc qui tombe écrase {n} pendant son combat contre {w}"),
        ("fallingStalactite", 0) => format!("Une concrétion qui tombe transperce {n}"),
        ("fallingStalactite", 1) => format!("Une concrétion qui tombe transperce {n} pendant son combat contre {w}"),
        ("stalagmite", 0) => format!("{n} s'empale sur une concrétion"),
        ("stalagmite", 1) => format!("{n} s'empale sur une concrétion en combattant {w}"),
        ("cactus", 0) => format!("Un saboten pique {n} à mort"),
        ("cactus", 1) => format!("{n} se jette contre un saboten en fuyant {w}"),
        ("sweetBerryBush", 0) => format!("{n} se pique à mort dans un buisson de kokemomo"),
        ("sweetBerryBush", 1) => format!("{n} se pique à mort dans un buisson de kokemomo en fuyant {w}"),
        ("cramming", 0) => format!("{n} meurt écrasé dans la foule"),
        ("cramming", 1) => format!("{w} écrase {n} dans la foule"),
        ("drown", 0) => format!("{n} se noie"),
        ("drown", 1) => format!("{n} se noie en fuyant {w}"),
        ("fall", 0) => format!("{n} heurte le sol trop fort"),
        ("fall", 1) => format!("{n} heurte le sol trop fort en fuyant {w}"),
        ("flyIntoWall", 0) => format!("{n} se fracasse contre un mur en plein vol"),
        ("flyIntoWall", 1) => format!("{n} se fracasse contre un mur en plein vol en fuyant {w}"),
        ("hail", 0) => format!("{n} meurt sous la grêle"),
        ("hail", 1) => format!("{n} meurt sous la grêle en fuyant {w}"),
        ("earthHeat", 0) => format!("{n} a cuit dans les profondeurs de la Terre"),
        ("earthHeat", 1) => format!("{n} a cuit dans les profondeurs de la Terre en fuyant {w}"),
        ("electrocution", _) => format!("{n} meurt électrocuté"),
        ("heatStroke", 0) => format!("{n} meurt de chaud"),
        ("heatStroke", 1) => format!("{n} meurt de chaud en fuyant {w}"),
        ("thirst", 0) => format!("{n} meurt de soif"),
        ("thirst", 1) => format!("{n} meurt de soif en fuyant {w}"),
        ("thinAir", 0) => format!("{n} meurt faute d'air, trop haut"),
        ("thinAir", 1) => format!("{n} meurt faute d'air en fuyant {w}"),
        ("freeze", 0) => format!("{n} meurt de froid"),
        ("freeze", 1) => format!("{w} gèle {n} à mort"),
        ("generic", 0) => format!("{n} meurt"),
        ("generic", 1) => format!("{n} meurt à cause de {w}"),
        ("genericKill", 0) => format!("{n} est tué"),
        ("genericKill", 1) => format!("{n} est tué en combattant {w}"),
        ("hotFloor", 0) => format!("{n} découvre que le sol est de la roche ardente"),
        ("hotFloor", 1) => format!("{n} marche sur la roche ardente à cause de {w}"),
        ("sulfurCubeHot", 0) => format!("{n} découvre que le sol n'est pas seul à brûler"),
        ("sulfurCubeHot", 1) => format!("{w} montre à {n} que le sol n'est pas seul à brûler"),
        ("sulfurCubeHot", 2) => format!("{w} montre à {n} avec [{i}] que le sol n'est pas seul à brûler"),
        ("inFire", 0) => format!("{n} part en fumée"),
        ("inFire", 1) => format!("{n} marche dans le feu en combattant {w}"),
        ("inWall", 0) => format!("{n} étouffe dans un mur"),
        ("inWall", 1) => format!("{n} étouffe dans un mur en combattant {w}"),
        ("lava", 0) => format!("{n} a voulu nager dans la lave"),
        ("lava", 1) => format!("{n} a voulu nager dans la lave pour fuir {w}"),
        ("lightningBolt", 0) => format!("La foudre de Raijin frappe {n}"),
        ("lightningBolt", 1) => format!("La foudre de Raijin frappe {n} pendant son combat contre {w}"),
        ("onFire", 0) => format!("Les flammes emportent {n}"),
        ("onFire", 1) => format!("{n} brûle vif en combattant {w}"),
        ("outOfWorld", 0) => format!("{n} tombe hors du monde"),
        ("outOfWorld", 1) => format!("{n} ne voulait pas vivre dans le même monde que {w}"),
        ("outsideBorder", 0) => format!("{n} a quitté les limites de ce monde"),
        ("outsideBorder", 1) => format!("{n} a quitté les limites de ce monde en combattant {w}"),
        ("starve", 0) => format!("{n} meurt de faim"),
        ("starve", 1) => format!("{n} meurt de faim en combattant {w}"),
        ("wither", 0) => format!("La malédiction emporte {n}"),
        ("wither", 1) => format!("La malédiction emporte {n} pendant son combat contre {w}"),
        ("badRespawnPoint", _) => format!("{n} est tué par [Conception volontaire du jeu]"),
        _ => return None,
    })
}

/// G24 : la chute (death.fell.*) : d'ou l'on est tombe seul, ou qui a fait tomber (assist), ou qui a acheve
/// apres la chute (finish).
fn fall_line(n: &str, knock: &Cause, killer: Option<&str>, killer_with: Option<&str>) -> String {
    if !is_fall(knock.kind) && knock.kind != blessure::Dmg::Void {
        if let Some(w) = knock.who.as_deref().filter(|w| Some(*w) != killer) {
            return match knock.with.as_deref() {
                Some(i) => format!("{w} condamne {n} à la chute avec [{i}]"),
                None => format!("{w} condamne {n} à la chute"),
            };
        }
        return match (killer, killer_with) {
            (Some(k), Some(i)) => format!("{n} tombe trop loin et {k} l'achève avec [{i}]"),
            (Some(k), None) => format!("{n} tombe trop loin et {k} l'achève"),
            _ => format!("{n} est condamné à la chute"),
        };
    }
    match knock.place.unwrap_or(fell::GENERIC) {
        fell::LADDER => format!("{n} tombe d'une échelle"),
        fell::VINES => format!("{n} tombe de lianes"),
        fell::WEEPING => format!("{n} tombe de lianes shidare"),
        fell::TWISTING => format!("{n} tombe de lianes nejire"),
        fell::SCAFFOLDING => format!("{n} tombe d'un échafaudage"),
        fell::OTHER => format!("{n} tombe en grimpant"),
        _ => format!("{n} tombe de haut"),
    }
}

/// G24 : le message de mort (CombatTracker.getDeathMessage) : rien de retenu, « meurt » ; un coup de chute avec
/// une chute qui compte, le message de chute ; sinon celui du dernier coup (DamageSource.getLocalizedDeathMessage) :
/// avec son auteur et son arme nommee s'il en a, ou, sans auteur, avec qui a droit a la mort (`.player`).
pub fn death_line(n: &str, combat: &Combat, now: u64) -> String {
    let Some(last) = combat.entries.last() else { return format!("{n} meurt") };
    if last.kind == blessure::Dmg::Fall {
        if let Some(knock) = combat.worst_fall() {
            return fall_line(n, knock, last.who.as_deref(), last.with.as_deref());
        }
    }
    let id = msg_id(last);
    let seul = last.who.is_none().then(|| say(id, 3, n, "", "")).flatten();
    let base = || seul.clone().or_else(|| say(id, 0, n, last.who.as_deref().unwrap_or(""), "")).unwrap_or_else(|| format!("{n} meurt"));
    match last.who.as_deref() {
        // L'explosion d'un auteur a son propre message (explosion.player).
        Some(w) if id == "explosion" => say(id, if last.with.is_some() { 2 } else { 1 }, n, w, last.with.as_deref().unwrap_or("")).unwrap_or_else(base),
        Some(w) => last.with.as_deref().and_then(|i| say(id, 2, n, w, i)).unwrap_or_else(base),
        None => combat.credit(now).and_then(|k| say(id, 1, n, k, "")).unwrap_or_else(base),
    }
}

/// Le message de mort d'une seule blessure (sans combat retenu autour).
#[cfg(test)]
pub fn death_message(name: &str, cause: Option<&Cause>) -> String {
    let combat = Combat { entries: cause.into_iter().cloned().collect(), ..Combat::default() };
    death_line(name, &combat, 0)
}

impl Server {
    /// Peut-on dormir maintenant : la nuit (du soir, 12 542 ticks, a l'aube, 23 459 ticks), ou pendant l'orage.
    pub(crate) fn sleep_time(&self) -> bool {
        let t = self.time * 24000.0;
        (12542.0..23460.0).contains(&t) || (self.weather.rain && self.weather.thunder)
    }

    /// Peut-on dormir ici : sur la Terre, quand le soleil est couche en ce lieu, ou que l'orage y gronde.
    pub(crate) fn sleep_time_en(&self, p: [i32; 3]) -> bool {
        if !shared::terre::globe(self.dim) {
            return self.sleep_time();
        }
        let t = self.temps_terre(p);
        self.soleil_en(p) < -0.03 || (t.pluie && t.orage)
    }

    /// Un monstre rode-t-il a moins de 8 blocs du futon (5 en hauteur) ?
    pub(crate) fn monsters_near(&self, bed: [i32; 3]) -> bool {
        let b = Vec3::new(bed[0] as f64 + 0.5, bed[1] as f64, bed[2] as f64 + 0.5);
        // Le gaki ne tient eveille que fache (ZombifiedPiglin.isPreventingPlayerRest).
        self.mobs.iter().any(|m| shared::mobs::hostile(m.kind) && (m.kind != shared::mobs::GAKI || m.gaki.at.is_some()) && m.hp > 0.0 && (m.pos.x - b.x).abs() <= 8.0 && (m.pos.z - b.z).abs() <= 8.0 && (m.pos.y - b.y).abs() <= 5.0)
    }

    /// Les deux moities du futon (ou de la natte goza) dont `pos` est une moitie : le chevet, puis le pied. Un futon
    /// d'avant, d'une seule case, est a la fois l'un et l'autre. None si ce n'est pas un futon, ou si l'autre moitie
    /// manque.
    pub(crate) fn bed_halves(&self, pos: [i32; 3]) -> Option<([i32; 3], [i32; 3])> {
        let (b, m) = self.world.get(pos).filter(|(b, _)| blocks::is_bed(*b))?;
        if m & blocks::BED_PAIR == 0 {
            return Some((pos, pos));
        }
        let other = shared::signal::add(pos, blocks::bed_other(m));
        // La meme sorte de futon, tournee de meme, et l'autre moitie.
        self.world.get(other).filter(|(ob, om)| *ob == b && (om ^ m) & (blocks::BED_HEAD | blocks::BED_PAIR | 3) == blocks::BED_HEAD)?;
        Some(if m & blocks::BED_HEAD != 0 { (pos, other) } else { (other, pos) })
    }

    /// Marque le futon occupe ou libre, sur ses deux moities.
    fn set_occupied(&mut self, head: [i32; 3], on: bool) {
        let Some((head, foot)) = self.bed_halves(head) else { return };
        for p in [head, foot] {
            if let Some((b, m)) = self.world.get(p) {
                let nm = if on { m | blocks::BED_OCCUPIED } else { m & !blocks::BED_OCCUPIED };
                if nm != m {
                    self.world.set(p, b, nm);
                }
            }
        }
    }

    /// Se coucher dans le futon dont `bed` est une moitie.
    pub(crate) fn lie_down(&mut self, id: u32, bed: [i32; 3]) {
        let Some((head, foot)) = self.bed_halves(bed) else { return };
        let Some((b, _)) = self.world.get(head) else { return };
        let Some(c) = self.clients.get(&id) else { return };
        if c.sleeping.is_some() || c.dead {
            return;
        }
        // Quelqu'un y dort deja (on s'en tient aux dormeurs : la marque du futon, elle, peut dater).
        if self.clients.iter().any(|(o, c)| *o != id && c.sleeping.is_some_and(|(at, _)| at == head)) {
            self.info(id, "Ce futon est occupé");
            return;
        }
        // Trop loin de ses deux moities : plus de trois blocs, ou plus de deux en hauteur.
        let (pos, creative) = (c.pos, c.mode == shared::rules::CREATIVE);
        let reach = |p: [i32; 3]| (pos[0] - p[0] as f64 - 0.5).abs() <= 3.0 && (pos[1] - p[1] as f64).abs() <= 2.0 && (pos[2] - p[2] as f64 - 0.5).abs() <= 3.0;
        if !reach(head) && !reach(foot) {
            self.info(id, "Impossible de se reposer : le futon est trop loin");
            return;
        }
        // Un bloc plein au-dessus du chevet ou du pied : on ne peut pas s'y etendre.
        let blocked = |p: [i32; 3]| self.world.get([p[0], p[1] + 1, p[2]]).is_some_and(|(a, _)| blocks::opaque(a));
        if blocked(head) || blocked(foot) {
            self.info(id, "Ce futon est encombré");
            return;
        }
        // Le futon devient le point de reapparition, de jour comme de nuit ; pas la natte goza.
        if b != blocks::GOZA {
            let dim = self.dim;
            let Some(c) = self.clients.get_mut(&id) else { return };
            let fresh = c.home != Some(bed_spot(head)) || c.home_dim != dim;
            c.home = Some(bed_spot(head));
            c.home_dim = dim;
            let fresh = fresh || self.forced_spawn(id).is_some();
            self.forget_forced_spawn(id);
            if fresh {
                self.info(id, "Point de réapparition défini");
            }
        }
        if !self.sleep_time_en(head) {
            self.info(id, "On ne dort que la nuit ou pendant l'orage");
            return;
        }
        if !creative && self.monsters_near(head) {
            self.info(id, "Impossible de dormir : des monstres rôdent tout près");
            return;
        }
        // Un villageois y dormait : il se leve (et cherchera un autre futon).
        self.evict_sleeper(head);
        self.set_occupied(head, true);
        let dim = self.dim;
        let Some(c) = self.clients.get_mut(&id) else { return };
        c.sleeping = Some((head, 0));
        c.sleep_dim = dim;
        c.kiroku.add(shared::kiroku::SLEEP, 1);
        // Se coucher remet a zero le temps sans repos (le makura-gaeshi ne vient plus).
        c.rest = 0;
        self.emaki_event(id, shared::emaki::ev::SLEEP);
        let Some(c) = self.clients.get_mut(&id) else { return };
        let at = sleep_spot(head, foot, b == blocks::GOZA);
        c.pos = at;
        c.prev = at;
        c.fall_peak = at[1];
        c.send(ServerMsg::Sleep { bed: Some(at) });
        self.act(id, act::SLEEP);
    }

    /// Se relever (ou etre reveille) : on se retrouve debout a cote du futon, qui redevient libre ; la natte goza
    /// se defait (sa regle `destroy_on_leave`).
    pub(crate) fn wake(&mut self, id: u32) {
        let Some(c) = self.clients.get_mut(&id) else { return };
        let Some((head, slept)) = c.sleeping.take() else { return };
        c.gestes.attend = 0;
        c.send(ServerMsg::Sleep { bed: None });
        let lit = c.sleep_dim;
        let (yaw, gone) = (c.yaw, c.dead || c.dim != lit);
        self.act(id, act::WAKE);
        let back = self.dim;
        self.enter(lit);
        if let Some((head, foot)) = self.bed_halves(head) {
            self.set_occupied(head, false);
            let goza = self.world.get(head).is_some_and(|(b, _)| b == blocks::GOZA);
            if !gone {
                // A defaut de place autour, on se releve sur le futon meme.
                let up = self.stand_up_spot(head, foot, yaw).unwrap_or([head[0] as f64 + 0.5, head[1] as f64 + 1.1, head[2] as f64 + 0.5]);
                if let Some(c) = self.clients.get_mut(&id) {
                    c.pos = up;
                    c.prev = up;
                    c.fall_peak = up[1];
                    c.send(ServerMsg::Teleport { pos: up });
                }
            }
            if goza {
                self.world.set(head, AIR, 0);
                self.world.set(foot, AIR, 0);
                self.sound(head, shared::proto::sound::BLOC, shared::proto::sound::BLOC_GOZA_QUITTEE);
            }
        }
        self.range_sac(id);
        self.enter(back);
        // Ses neko se levent du futon, et lui laissent parfois un cadeau (voir `compagnons`).
        self.cat_gifts(id, slept);
    }

    /// Ou se tenir debout dans la case `cell` (DismountHelper.findSafeDismountLocation) : sur ce qu'elle contient
    /// de bas, sinon sur le bloc du dessous ; il faut un appui, la place d'un joueur, et, avec `safe`, rien qui
    /// brule ou pique.
    pub(crate) fn stand_in(&self, cell: [i32; 3], safe: bool) -> Option<[f64; 3]> {
        let danger = |b: blocks::B| matches!(b, LAVA | blocks::FIRE | blocks::CACTUS | shared::apport::SAGUARO | blocks::EMBER | blocks::ONIBI);
        let (b, m) = self.world.get(cell)?;
        if safe && danger(b) {
            return None;
        }
        let top = |b: blocks::B, m: u8, p: [i32; 3]| {
            let near = |dx: i32, dz: i32| self.world.get([p[0] + dx, p[1], p[2] + dz]).unwrap_or((AIR, 0));
            blocks::boxes_in(b, m, true, near).iter().map(|x| x[4] as f64).fold(f64::NEG_INFINITY, f64::max)
        };
        let under = [cell[0], cell[1] - 1, cell[2]];
        let mut floor = if blocks::solid(b, m) { top(b, m, cell) } else { f64::NEG_INFINITY };
        if floor == f64::NEG_INFINITY {
            let (ub, um) = self.world.get(under)?;
            if !blocks::solid(ub, um) {
                return None;
            }
            floor = top(ub, um, under) - 1.0;
            if safe && floor <= 0.0 && danger(ub) {
                return None;
            }
        }
        if !floor.is_finite() || floor >= 1.0 {
            return None;
        }
        let at = Vec3::new(cell[0] as f64 + 0.5, cell[1] as f64 + floor, cell[2] as f64 + 0.5);
        (!shared::physics::d::overlaps(&self.world, at, 0.3, 1.8)).then_some([at.x, at.y, at.z])
    }

    /// Ou se relever du futon (AbstractBedBlock.findStandUpPosition) : sur le cote d'abord (celui ou l'on ne regarde
    /// pas), puis en faisant le tour par le pied, enfin sur le futon ; les endroits surs d'abord.
    pub(crate) fn stand_up_spot(&self, head: [i32; 3], foot: [i32; 3], yaw: f64) -> Option<[f64; 3]> {
        if head == foot {
            // Le futon d'une seule case : autour de lui, puis dessus.
            let around = [[1, 0], [1, -1], [0, -1], [-1, -1], [-1, 0], [-1, 1], [0, 1], [1, 1], [0, 0]];
            return [true, false].into_iter().find_map(|safe| around.iter().find_map(|o| self.stand_in([head[0] + o[0], head[1], head[2] + o[1]], safe)));
        }
        let f = [head[0] - foot[0], head[2] - foot[2]];
        // La droite du futon ; si l'on regarde de ce cote, on se releve de l'autre.
        let right = [-f[1], f[0]];
        let look = [yaw.sin(), yaw.cos()];
        let s = if right[0] as f64 * look[0] + right[1] as f64 * look[1] > 0.0 { [-right[0], -right[1]] } else { right };
        let spots = [
            [s[0], s[1]],
            [s[0] - f[0], s[1] - f[1]],
            [s[0] - 2 * f[0], s[1] - 2 * f[1]],
            [-2 * f[0], -2 * f[1]],
            [-s[0] - 2 * f[0], -s[1] - 2 * f[1]],
            [-s[0] - f[0], -s[1] - f[1]],
            [-s[0], -s[1]],
            [-s[0] + f[0], -s[1] + f[1]],
            [f[0], f[1]],
            [s[0] + f[0], s[1] + f[1]],
            [0, 0],
            [-f[0], -f[1]],
        ];
        [true, false].into_iter().find_map(|safe| spots.iter().find_map(|o| self.stand_in([head[0] + o[0], head[1], head[2] + o[1]], safe)))
    }

    /// Chaque tick : les dormeurs comptent leurs ticks ; quand assez dorment depuis cinq secondes, la nuit
    /// passe. Un futon casse reveille celui qui y dormait.
    pub(crate) fn tick_sleep(&mut self) {
        let sleepers: Vec<(u32, [i32; 3])> = self.clients.iter().filter_map(|(id, c)| c.sleeping.map(|(b, _)| (*id, b))).collect();
        if sleepers.is_empty() {
            return;
        }
        for (id, bed) in &sleepers {
            let (lit, gone) = self.clients.get(id).map_or((self.dim, true), |c| (c.sleep_dim, c.dead || c.dim != c.sleep_dim));
            self.enter(lit);
            if gone || self.bed_halves(*bed).is_none() {
                self.wake(*id);
            }
        }
        for c in self.clients.values_mut() {
            if let Some((_, t)) = c.sleeping.as_mut() {
                *t += 1;
            }
        }
        // Chaque pays dort pour lui : la nuit d'ici est le jour des autres.
        let mut pays: Vec<shared::terre::Terre> = self.clients.values().filter(|c| c.sleeping.is_some()).map(|c| c.dim).collect();
        pays.sort_unstable();
        pays.dedup();
        for dim in pays {
            self.enter(dim);
            self.nuit_de(dim);
        }
    }

    /// La nuit du monde actif `dim` passe si assez de ses joueurs dorment.
    fn nuit_de(&mut self, dim: shared::terre::Terre) {
        // Qui compte : ceux de ce monde qui ne sont pas spectateurs.
        let players: Vec<&Client> = self.clients.values().filter(|c| c.ready && !c.dead && c.dim == dim && shared::terre::lits(c.dim) && c.mode != shared::rules::SPECTATOR).collect();
        let asleep = players.iter().filter(|c| c.sleeping.is_some_and(|(_, t)| t >= SLEEP_TICKS)).count();
        let lying = players.iter().filter(|c| c.sleeping.is_some()).count();
        let need = ((players.len() * self.game.get(shared::gamerules::SLEEPING_PERCENTAGE) as usize).div_ceil(100)).max(1);
        // Ou en est-on : « 1/2 joueurs dorment ».
        if self.tick % 20 == 0 && players.len() > 1 {
            let text = format!("{lying}/{need} joueurs dorment");
            for c in self.clients.values().filter(|c| c.sleeping.is_some() && c.dim == dim) {
                c.send(ServerMsg::Info { text: text.clone() });
            }
        }
        let lit = self.clients.values().find(|c| c.sleeping.is_some() && c.dim == dim).map_or([0; 3], |c| c.pos.map(|v| v.floor() as i32));
        if asleep >= need && self.sleep_time_en(lit) {
            // L'aube du lendemain ici ; l'horloge est la meme pour tous les mondes, les autres pays avancent d'autant.
            // L'averse d'ici passe avec la nuit.
            if shared::terre::globe(dim) {
                // Le prochain lever du soleil a ce lit ; pendant la nuit polaire, huit heures plus tard.
                use shared::planete::{astres, globe};
                let ici = astres::instant(self.day, self.time);
                let t = astres::prochain_lever(ici, globe::direction(lit[0] as f64, lit[2] as f64)).unwrap_or(ici + 1.0 / 3.0) + 0.01 - astres::EPOQUE;
                (self.day, self.time) = (t.floor() as u64, t.fract());
            } else {
                self.time = 0.0;
                self.day += 1;
            }
            self.dire_l_heure();
            (self.weather.rain, self.weather.thunder, self.weather.rain_t, self.weather.thunder_t) = (false, false, 0, 0);
            self.send_weather();
            let sleepers: Vec<u32> = self.clients.iter().filter(|(_, c)| c.sleeping.is_some() && c.dim == dim).map(|(id, _)| *id).collect();
            for id in sleepers {
                self.wake(id);
            }
        }
    }

    /// Ou reapparaitre : a cote du futon s'il est encore la et qu'on peut s'y relever, sinon pres du point
    /// d'apparition du monde ; et dans quel monde.
    pub(crate) fn respawn_point(&mut self, id: u32) -> ([f64; 3], shared::terre::Terre) {
        let (home, yaw) = self.clients.get(&id).map_or((None, 0.0), |c| (c.home.filter(|_| shared::terre::lits(c.home_dim)).map(|h| (h, c.home_dim)), c.yaw));
        if let Some((h, dim)) = home.filter(|(_, d)| shared::terre::existe(*d)) {
            self.enter(dim);
            let bed = [h[0].floor() as i32, (h[1] - 0.6).round() as i32, h[2].floor() as i32];
            // La natte goza ne garde pas de point de reapparition.
            let halves = self.bed_halves(bed).filter(|(head, _)| self.world.get(*head).is_some_and(|(b, _)| b != blocks::GOZA));
            if let Some(at) = halves.and_then(|(head, foot)| self.stand_up_spot(head, foot, yaw)) {
                return (at, dim);
            }
            if let Some(c) = self.clients.get_mut(&id) {
                c.home = None;
            }
            self.info(id, "Votre futon a disparu, ou il est bloqué");
        }
        // Sur la Terre, chacun renait ou il est ne.
        if shared::terre::globe(self.naissance) {
            let qui = self.compte_de(id).unwrap_or_default();
            if let Some(p) = self.berceau(&qui) {
                self.enter(self.naissance);
                return (p, self.naissance);
            }
        }
        (self.spawn_spot(), self.naissance)
    }

    /// Un point sur pres du point d'apparition du monde, a `rayon_apparition` blocs au plus (10 par defaut) :
    /// une colonne au hasard dont le sol est solide et sec. G57 : en generation 4, comme Minecraft
    /// (ServerPlayer.adjustSpawnLocation) : le rayon borne par la distance au mur du monde, toutes les colonnes du
    /// carre visitees d'un pas premier avec leur nombre a partir d'une au hasard, la premiere ou l'on tient.
    pub(crate) fn spawn_spot(&mut self) -> [f64; 3] {
        let base = self.spawn;
        let r = self.game.get(shared::gamerules::RESPAWN_RADIUS);
        if r == 0 {
            return base;
        }
        self.enter(self.naissance);
        if self.world.gen >= 4 {
            let wall = self.border_in(self.naissance).distance(base[0], base[2]).floor() as i32;
            let r = if wall <= 1 { 1 } else { r.min(wall) };
            let side = 2 * r + 1;
            let n = side * side;
            let step = if n <= 16 { n - 1 } else { 17 };
            let start = self.rng.range(0, n);
            for l in 0..n {
                let i = (start + step * l) % n;
                let (x, z) = (base[0].floor() as i32 + i % side - r, base[2].floor() as i32 + i / side - r);
                self.world.ensure((x >> 4, z >> 4));
                let world = &self.world;
                if let Some(y) = shared::gen::respawn_y(|y| world.get([x, y as i32, z]).unwrap_or((AIR, 0))) {
                    return [x as f64 + 0.5, y as f64, z as f64 + 0.5];
                }
            }
            return base;
        }
        for _ in 0..20 {
            let (x, z) = (base[0].floor() as i32 + self.rng.range(-r, r + 1), base[2].floor() as i32 + self.rng.range(-r, r + 1));
            self.world.ensure((x >> 4, z >> 4));
            let top = self.world.column_find(x, z, |b, _| b != AIR);
            let Some(y) = top else { continue };
            let ground = self.world.get([x, y, z]).map_or(AIR, |g| g.0);
            if blocks::solid(ground, 0) && !matches!(ground, WATER | LAVA) {
                return [x as f64 + 0.5, y as f64 + 1.0, z as f64 + 0.5];
            }
        }
        base
    }
}

/// Le point de reapparition que garde un joueur : le milieu du chevet `bed` de son futon.
pub fn bed_spot(bed: [i32; 3]) -> [f64; 3] {
    [bed[0] as f64 + 0.5, bed[1] as f64 + 0.6, bed[2] as f64 + 0.5]
}

/// Ou repose un joueur couche : ses pieds au bout du pied du futon, la tete sur l'oreiller du chevet ; au milieu
/// d'un futon d'une seule case. La natte goza est plus basse.
pub fn sleep_spot(head: [i32; 3], foot: [i32; 3], goza: bool) -> [f64; 3] {
    let (dx, dz) = ((head[0] - foot[0]) as f64, (head[2] - foot[2]) as f64);
    [foot[0] as f64 + 0.5 - 0.36 * dx, foot[1] as f64 + if goza { 0.29 } else { 0.6 }, foot[2] as f64 + 0.5 - 0.36 * dz]
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::blocks::STONE;
    use std::sync::mpsc;

    fn lab() -> (Server, [i32; 3]) {
        let mut srv = Server::new(7, None);
        for key in [(0, -1), (0, 0), (0, 1), (-1, 0), (1, 0), (-1, -1), (1, 1), (-1, 1), (1, -1)] {
            srv.world.ensure(key);
        }
        for dz in -12..=12 {
            for dx in -12..=12 {
                srv.world.set([8 + dx, 300, 8 + dz], STONE, 0);
                for dy in 1..=6 {
                    srv.world.set([8 + dx, 300 + dy, 8 + dz], AIR, 0);
                }
            }
        }
        srv.world.updates.clear();
        srv.spawn = [8.5, 301.0, 8.5];
        (srv, [8, 301, 8])
    }

    fn player(srv: &mut Server, id: u32, at: [f64; 3]) -> mpsc::Receiver<ServerMsg> {
        let (tx, rx) = mpsc::channel();
        let mut cl = Client::new(tx, at);
        cl.ready = true;
        cl.on_ground = true;
        cl.name = format!("Joueur{id}");
        srv.clients.insert(id, cl);
        rx
    }

    /// Pose un futon (ou une natte) de deux cases : le pied en `foot`, le chevet vers DIRS4[dir]. Renvoie le chevet.
    fn futon(srv: &mut Server, foot: [i32; 3], dir: u8, b: blocks::B) -> [i32; 3] {
        let head = shared::signal::add(foot, shared::signal::DIRS4[dir as usize]);
        srv.world.set(foot, b, blocks::bed_meta(dir, false));
        srv.world.set(head, b, blocks::bed_meta(dir, true));
        srv.world.updates.clear();
        head
    }

    /// Le futon se pose sur deux cases, le pied devant soi et le chevet plus loin ; ses deux moities partent
    /// ensemble, et il ne tombe qu'une fois, de son chevet.
    #[test]
    fn futons_are_laid_in_two_halves() {
        let (mut srv, c) = lab();
        let _rx = player(&mut srv, 1, [c[0] as f64 + 0.5, c[1] as f64, c[2] as f64 + 0.5]);
        let red = shared::dyes::futon(shared::dyes::RED);
        let give = |srv: &mut Server| {
            let cl = srv.clients.get_mut(&1).unwrap();
            cl.sel = 0;
            cl.inv[0] = Some(Stack::new(red as shared::items::Id, 1));
        };
        let dropped = |srv: &Server| srv.tombes(red as shared::items::Id);
        // Le joueur regarde vers +x.
        srv.clients.get_mut(&1).unwrap().yaw = std::f64::consts::FRAC_PI_2;
        let floor = [c[0] + 2, c[1] - 1, c[2]];
        let (foot, head) = ([c[0] + 2, c[1], c[2]], [c[0] + 3, c[1], c[2]]);
        // Pas de place pour le chevet : rien ne se pose.
        srv.world.set(head, STONE, 0);
        give(&mut srv);
        assert!(!srv.place(1, floor, foot));
        assert_eq!(srv.world.get(foot), Some((AIR, 0)));
        srv.world.set(head, AIR, 0);
        assert!(srv.place(1, floor, foot));
        assert_eq!(srv.world.get(foot), Some((red, blocks::bed_meta(0, false))));
        assert_eq!(srv.world.get(head), Some((red, blocks::bed_meta(0, true))));
        assert!(srv.clients[&1].inv[0].is_none(), "le futon ne s'empile pas");
        assert_eq!(srv.bed_halves(foot), Some((head, foot)));
        assert_eq!(srv.bed_halves(head), Some((head, foot)));
        // Casser le pied emporte le chevet : un futon tombe, pas deux.
        srv.break_block(foot, true);
        assert_eq!((srv.world.get(foot), srv.world.get(head)), (Some((AIR, 0)), Some((AIR, 0))));
        assert_eq!(dropped(&srv), 1);
        // Casser le chevet emporte le pied.
        give(&mut srv);
        assert!(srv.place(1, floor, foot));
        srv.break_block(head, true);
        assert_eq!((srv.world.get(foot), srv.world.get(head)), (Some((AIR, 0)), Some((AIR, 0))));
        assert_eq!(dropped(&srv), 2);
        // En creatif (sans recolte), rien ne tombe.
        give(&mut srv);
        assert!(srv.place(1, floor, foot));
        srv.break_block(foot, false);
        assert_eq!(dropped(&srv), 2);
        // Une moitie qui perd l'autre se defait d'elle-meme : le pied ne rend rien, le chevet rend le futon.
        give(&mut srv);
        assert!(srv.place(1, floor, foot));
        srv.world.set(head, AIR, 0);
        assert_eq!(srv.bed_halves(foot), None);
        srv.tick_updates();
        assert_eq!(srv.world.get(foot), Some((AIR, 0)));
        assert_eq!(dropped(&srv), 2);
        give(&mut srv);
        assert!(srv.place(1, floor, foot));
        srv.world.set(foot, AIR, 0);
        srv.tick_updates();
        assert_eq!(srv.world.get(head), Some((AIR, 0)));
        assert_eq!(dropped(&srv), 3);
    }

    /// On se couche par l'une ou l'autre moitie, a portee, sans rien au-dessus, seul dans le futon ; on se
    /// releve a cote de lui.
    #[test]
    fn sleeping_in_a_futon() {
        let (mut srv, c) = lab();
        let foot = [c[0] + 1, c[1], c[2]];
        let head = futon(&mut srv, foot, 2, blocks::BED);
        let here = [c[0] as f64 + 0.5, c[1] as f64, c[2] as f64 + 0.5];
        let rx = player(&mut srv, 1, here);
        let said = |rx: &mpsc::Receiver<ServerMsg>| -> Vec<String> { rx.try_iter().filter_map(|m| if let ServerMsg::Info { text } = m { Some(text) } else { None }).collect() };
        srv.time = 0.75;
        // Trop loin : rien, pas meme le point de reapparition.
        srv.clients.get_mut(&1).unwrap().pos = [here[0] + 6.0, here[1], here[2]];
        srv.lie_down(1, foot);
        assert!(srv.clients[&1].sleeping.is_none() && srv.clients[&1].home.is_none());
        assert_eq!(said(&rx), vec!["Impossible de se reposer : le futon est trop loin"]);
        // Encombre : un bloc plein au-dessus du chevet.
        srv.clients.get_mut(&1).unwrap().pos = here;
        srv.world.set([head[0], head[1] + 1, head[2]], STONE, 0);
        srv.lie_down(1, foot);
        assert!(srv.clients[&1].sleeping.is_none() && srv.clients[&1].home.is_none());
        assert_eq!(said(&rx), vec!["Ce futon est encombré"]);
        srv.world.set([head[0], head[1] + 1, head[2]], AIR, 0);
        // Par le pied : on dort les pieds au bout du futon, la tete au chevet ; le futon est marque occupe.
        srv.lie_down(1, foot);
        assert_eq!(srv.clients[&1].sleeping, Some((head, 0)));
        assert_eq!(srv.clients[&1].pos, sleep_spot(head, foot, false));
        assert_eq!(srv.clients[&1].pos, [foot[0] as f64 + 0.5, foot[1] as f64 + 0.6, foot[2] as f64 + 0.14]);
        assert_eq!(srv.clients[&1].home, Some(bed_spot(head)));
        assert!([head, foot].iter().all(|p| srv.world.get(*p).unwrap().1 & blocks::BED_OCCUPIED != 0));
        // Un second joueur n'y entre pas.
        let rx2 = player(&mut srv, 2, [here[0], here[1], here[2] + 1.0]);
        srv.lie_down(2, head);
        assert!(srv.clients[&2].sleeping.is_none());
        assert_eq!(said(&rx2), vec!["Ce futon est occupé"]);
        // Au reveil : debout a la droite du futon (ou l'on ne regardait pas), le futon libre.
        srv.wake(1);
        assert_eq!(srv.clients[&1].pos, [head[0] as f64 - 0.5, head[1] as f64, head[2] as f64 + 0.5]);
        assert!([head, foot].iter().all(|p| srv.world.get(*p).unwrap().1 & blocks::BED_OCCUPIED == 0));
        assert_eq!(srv.world.get(head), Some((blocks::BED, blocks::bed_meta(2, true))));
        // Qui regarde vers la droite du futon (-x) se releve de l'autre cote.
        srv.clients.get_mut(&1).unwrap().pos = here;
        srv.clients.get_mut(&1).unwrap().yaw = -std::f64::consts::FRAC_PI_2;
        srv.lie_down(1, head);
        srv.wake(1);
        assert_eq!(srv.clients[&1].pos, [head[0] as f64 + 1.5, head[1] as f64, head[2] as f64 + 0.5]);
        // Qui s'en va en dormant libere le futon.
        srv.clients.get_mut(&1).unwrap().pos = here;
        srv.lie_down(1, head);
        assert!(srv.clients[&1].sleeping.is_some());
        srv.leave(1);
        assert!(srv.world.get(head).unwrap().1 & blocks::BED_OCCUPIED == 0);
        // Le futon casse sous un dormeur le reveille.
        srv.lie_down(2, foot);
        assert!(srv.clients[&2].sleeping.is_some());
        srv.break_block(head, false);
        srv.tick_sleep();
        assert!(srv.clients[&2].sleeping.is_none());
    }

    /// La natte goza : on n'y dort que la nuit, elle ne garde pas le point de reapparition, et se defait au reveil.
    #[test]
    fn the_goza_mat_lasts_one_night() {
        let (mut srv, c) = lab();
        let foot = [c[0] + 1, c[1], c[2]];
        let head = futon(&mut srv, foot, 2, blocks::GOZA);
        let _rx = player(&mut srv, 1, [c[0] as f64 + 0.5, c[1] as f64, c[2] as f64 + 0.5]);
        srv.time = 0.25;
        srv.lie_down(1, head);
        assert!(srv.clients[&1].sleeping.is_none() && srv.clients[&1].home.is_none());
        srv.time = 0.75;
        srv.lie_down(1, head);
        assert_eq!(srv.clients[&1].sleeping, Some((head, 0)));
        assert_eq!(srv.clients[&1].pos, sleep_spot(head, foot, true));
        assert!(srv.clients[&1].pos[1] < foot[1] as f64 + 0.3, "plus bas que sur un futon");
        assert!(srv.clients[&1].home.is_none());
        srv.wake(1);
        srv.tick_updates();
        assert_eq!((srv.world.get(head), srv.world.get(foot)), (Some((AIR, 0)), Some((AIR, 0))));
        assert!(srv.drops.is_empty(), "elle ne rend rien");
        assert_eq!(srv.clients[&1].pos[1], head[1] as f64, "debout sur le sol, a cote");
    }

    /// Tomber de neuf blocs sur un futon : la moitie de la hauteur compte (4,5 - 3 : un point) ; la natte goza
    /// n'amortit rien (six points).
    #[test]
    fn a_futon_halves_the_fall() {
        let (mut srv, c) = lab();
        let foot = [c[0], c[1], c[2]];
        futon(&mut srv, foot, 2, blocks::BED);
        let _rx = player(&mut srv, 1, [c[0] as f64 + 0.5, c[1] as f64 + 0.5625, c[2] as f64 + 0.5]);
        let fall = |srv: &mut Server, top: f64| -> f64 {
            let v = srv.clients.get_mut(&1).unwrap();
            (v.hp, v.inv_t) = (20.0, 0.0);
            let (x, y, z) = (v.pos[0], c[1] as f64 + top, v.pos[2]);
            srv.on_pos(1, [x, y + 9.0, z], 0.0, 0.0, false);
            srv.on_pos(1, [x, y, z], 0.0, 0.0, true);
            20.0 - srv.clients[&1].hp
        };
        // Neuf metres : neuf points sur une natte, trois sur un futon.
        assert_eq!(fall(&mut srv, 0.5625), 3.0);
        futon(&mut srv, foot, 2, blocks::GOZA);
        assert_eq!(fall(&mut srv, 0.25), 9.0);
        // Le saru-no-koshikake retient la moitie de la chute, comme le futon.
        srv.world.set(foot, blocks::SARU, shared::saru::meta(0, false));
        assert_eq!(fall(&mut srv, 0.625), 3.0);
    }

    #[test]
    fn sleeping_needs_the_night_quiet_and_five_seconds() {
        let (mut srv, c) = lab();
        let bed = [c[0] + 1, c[1], c[2]];
        srv.world.set(bed, blocks::BED, 0);
        let _a = player(&mut srv, 1, [c[0] as f64 + 0.5, c[1] as f64, c[2] as f64 + 0.5]);
        // Le jour : le point de reapparition change, mais on ne dort pas.
        srv.time = 0.25;
        srv.on_msg(1, ClientMsg::Use { target: Some((bed, [bed[0], bed[1] + 1, bed[2]])), hit: [128; 3] });
        assert_eq!(srv.clients[&1].home, Some(bed_spot(bed)));
        assert!(srv.clients[&1].sleeping.is_none());
        // La nuit, avec un oni tout pres : pas de sommeil.
        srv.time = 0.75;
        srv.spawn_mob(shared::mobs::ZOMBIE, Vec3::new(bed[0] as f64 + 4.5, bed[1] as f64, bed[2] as f64 + 0.5), 0.0, 20.0);
        srv.lie_down(1, bed);
        assert!(srv.clients[&1].sleeping.is_none());
        srv.mobs.clear();
        // Seul : cinq secondes couche, et c'est l'aube du lendemain.
        let day = srv.day;
        srv.set_weather(1, 5000);
        srv.lie_down(1, bed);
        assert!(srv.clients[&1].sleeping.is_some());
        for _ in 0..SLEEP_TICKS - 1 {
            srv.tick_sleep();
        }
        assert_eq!(srv.day, day, "pas encore");
        srv.tick_sleep();
        srv.tick_sleep();
        assert_eq!((srv.day, srv.time), (day + 1, 0.0));
        assert!(!srv.weather.rain && srv.clients[&1].sleeping.is_none(), "l'averse est passee, on est debout");
        // Deux joueurs : il faut que tous dorment (100 %), sauf a baisser la regle.
        srv.time = 0.75;
        let _b = player(&mut srv, 2, [c[0] as f64 + 3.5, c[1] as f64, c[2] as f64 + 0.5]);
        srv.lie_down(1, bed);
        for _ in 0..200 {
            srv.tick_sleep();
        }
        assert_eq!(srv.day, day + 1, "le second joueur veille");
        srv.game.0[shared::gamerules::SLEEPING_PERCENTAGE] = 50;
        srv.tick_sleep();
        assert_eq!(srv.day, day + 2);
        // Un coup reveille.
        srv.time = 0.75;
        srv.lie_down(1, bed);
        srv.hurt(1, 1.0, blessure::Dmg::Attack, Vec3::ZERO, false, 0);
        assert!(srv.clients[&1].sleeping.is_none());
    }

    #[test]
    fn death_messages_follow_the_fight() {
        let (mut srv, c) = lab();
        let rx = player(&mut srv, 1, [c[0] as f64 + 0.5, c[1] as f64, c[2] as f64 + 0.5]);
        let said = |rx: &std::sync::mpsc::Receiver<ServerMsg>| rx.try_iter().filter_map(|m| if let ServerMsg::Chat { text, .. } = m { Some(text) } else { None }).collect::<Vec<_>>();
        let oni = mob_label(shared::mobs::ZOMBIE);
        // Tombe seul d'une echelle de corde : la prise compte.
        srv.tick = 1000;
        srv.clients.get_mut(&1).unwrap().combat.climb = Some(fell::LADDER);
        srv.hurt(1, 40.0, blessure::Dmg::Fall, Vec3::ZERO, false, 0);
        srv.kill(1);
        assert!(said(&rx).iter().any(|t| t == "Joueur1 tombe d'une échelle"));
        srv.respawn(1);
        // Un oni le frappe, puis il tombe de 12 blocs : l'oni l'a condamne a la chute.
        srv.tick = 2000;
        srv.clients.get_mut(&1).unwrap().inv_t = 0.0;
        srv.blame = Some(Auteur::espece(shared::mobs::ZOMBIE));
        srv.hurt(1, 1.0, blessure::Dmg::Attack, Vec3::ZERO, false, 0);
        srv.tick = 2030;
        srv.clients.get_mut(&1).unwrap().inv_t = 0.0;
        srv.hurt(1, 40.0, blessure::Dmg::Fall, Vec3::ZERO, false, 0);
        srv.kill(1);
        let got = said(&rx);
        assert!(got.iter().any(|t| *t == format!("{oni} condamne Joueur1 à la chute")), "chute aidee {got:?}");
        srv.respawn(1);
        // Dans la lave, peu apres le coup d'un oni : il fuyait l'oni ; bien plus tard, il nageait seul.
        srv.tick = 3000;
        srv.clients.get_mut(&1).unwrap().inv_t = 0.0;
        srv.blame = Some(Auteur::espece(shared::mobs::ZOMBIE));
        srv.hurt(1, 1.0, blessure::Dmg::Attack, Vec3::ZERO, false, 0);
        srv.tick = 3050;
        srv.clients.get_mut(&1).unwrap().inv_t = 0.0;
        srv.hurt(1, 40.0, blessure::Dmg::Lava, Vec3::ZERO, false, 0);
        srv.kill(1);
        assert!(said(&rx).iter().any(|t| *t == format!("Joueur1 a voulu nager dans la lave pour fuir {oni}")), "lave en fuyant");
        srv.respawn(1);
        srv.tick = 4000;
        srv.clients.get_mut(&1).unwrap().inv_t = 0.0;
        srv.blame = Some(Auteur::espece(shared::mobs::ZOMBIE));
        srv.hurt(1, 1.0, blessure::Dmg::Attack, Vec3::ZERO, false, 0);
        srv.tick = 4400;
        srv.clients.get_mut(&1).unwrap().inv_t = 0.0;
        srv.hurt(1, 40.0, blessure::Dmg::Lava, Vec3::ZERO, false, 0);
        srv.kill(1);
        assert!(said(&rx).iter().any(|t| t == "Joueur1 a voulu nager dans la lave"), "le combat s'est tu");
        srv.respawn(1);
        // Le message du projectile : la boule de feu, le trident ; le dard ; /tuer.
        let one = |kind, who: Option<&str>, msg| death_message("Aiko", Some(&Cause { kind, who: who.map(str::to_string), msg, ..Default::default() }));
        assert_eq!(one(blessure::Dmg::Projectile, Some("Ren"), Some("trident")), "Ren empale Aiko");
        assert_eq!(one(blessure::Dmg::Projectile, Some("un okubi"), Some("fireball")), "un okubi grille Aiko d'une boule de feu");
        assert_eq!(one(blessure::Dmg::Attack, Some("une abeille"), Some("sting")), "Aiko meurt piqué");
        assert_eq!(one(blessure::Dmg::Explosion, None, Some("badRespawnPoint")), "Aiko est tué par [Conception volontaire du jeu]");
        assert_eq!(one(blessure::Dmg::Explosion, Some("Ren"), None), "Ren fait sauter Aiko");
        assert_eq!(one(blessure::Dmg::Explosion, None, None), "Aiko explose");
        srv.tick = 5000;
        srv.rules.cheats = true;
        let r = srv.command(1, "Joueur1", "tuer @s");
        let got = said(&rx);
        assert!(got.iter().any(|t| t == "Joueur1 est tué"), "/tuer {r:?} {got:?}");
    }

    #[test]
    fn death_messages_and_respawn() {
        let (mut srv, c) = lab();
        let rx = player(&mut srv, 1, [c[0] as f64 + 0.5, c[1] as f64, c[2] as f64 + 0.5]);
        srv.blame = Some(Auteur::espece(shared::mobs::ZOMBIE));
        srv.hurt(1, 30.0, blessure::Dmg::Attack, Vec3::ZERO, false, 0);
        srv.kill(1);
        let said: Vec<String> = rx.try_iter().filter_map(|m| if let ServerMsg::Chat { text, .. } = m { Some(text) } else { None }).collect();
        assert!(said.iter().any(|t| t == "un oni terrasse Joueur1"), "{said:?}");
        assert_eq!(death_message("Aiko", Some(&Cause { kind: blessure::Dmg::Fall, fall: 12.0, ..Default::default() })), "Aiko tombe de haut");
        assert_eq!(death_message("Aiko", Some(&Cause { kind: blessure::Dmg::Lava, ..Default::default() })), "Aiko a voulu nager dans la lave");
        // G7 : l'arme nommee se cite.
        let named = Cause { kind: blessure::Dmg::Attack, who: Some("Ren".into()), with: Some("Kusanagi".into()), ..Default::default() };
        assert_eq!(death_message("Aiko", Some(&named)), "Ren terrasse Aiko avec [Kusanagi]");
        let shot = Cause { kind: blessure::Dmg::Projectile, ..named };
        assert_eq!(death_message("Aiko", Some(&shot)), "Ren abat Aiko d'un tir de [Kusanagi]");
        // A cote de son futon s'il est la (du cote ou l'on ne regarde pas) ; sinon pres du point d'apparition, a
        // 10 blocs au plus.
        let foot = [c[0] + 3, c[1], c[2] + 3];
        let head = futon(&mut srv, foot, 0, blocks::BED);
        srv.clients.get_mut(&1).unwrap().home = Some(bed_spot(head));
        srv.respawn(1);
        assert_eq!(srv.clients[&1].pos, [head[0] as f64 + 0.5, head[1] as f64, head[2] as f64 - 0.5]);
        srv.kill(1);
        srv.world.set(head, AIR, 0);
        srv.world.set(foot, AIR, 0);
        srv.respawn(1);
        let p = srv.clients[&1].pos;
        assert!((p[0] - srv.spawn[0]).abs() <= 10.5 && (p[2] - srv.spawn[2]).abs() <= 10.5, "{p:?}");
        assert!(srv.clients[&1].home.is_none(), "le futon perdu est oublie");
    }
}
