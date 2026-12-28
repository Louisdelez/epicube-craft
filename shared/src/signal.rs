//! Ce qui se pousse et se touche, commun au serveur (qui le simule) et au client (qui le dessine). Le courant, lui, est dans
//! `science`.
//! - un levier, un bouton, une dalle pousse ce qu'il touche, et a travers le bloc plein ou il est accroche ;
//! - la tringlerie des vieux temples tire d'un bout a l'autre ;
//! - un fil de cuivre se relie a ses voisins, et grimpe d'un bloc comme elle.
use crate::blocks::*;

pub type P3 = [i32; 3];
/// Lecture d'un bloc : (identifiant, metadonnee) ; (AIR, 0) hors du monde charge.
pub type Get<'a> = &'a dyn Fn(P3) -> (B, u8);

pub const DIRS4: [P3; 4] = [[1, 0, 0], [-1, 0, 0], [0, 0, 1], [0, 0, -1]];
/// Meme ordre que les faces des cubes : +X, -X, +Y, -Y, +Z, -Z.
pub const DIRS6: [P3; 6] = [[1, 0, 0], [-1, 0, 0], [0, 1, 0], [0, -1, 0], [0, 0, 1], [0, 0, -1]];
/// Directions d'accroche (du bloc vers son support) : sol, quatre murs, plafond.
pub const ATTACH: [P3; 6] = [[0, -1, 0], [1, 0, 0], [-1, 0, 0], [0, 0, 1], [0, 0, -1], [0, 1, 0]];
const UP: P3 = [0, 1, 0];
const DOWN: P3 = [0, -1, 0];

pub fn add(p: P3, d: P3) -> P3 {
    [p[0] + d[0], p[1] + d[1], p[2] + d[2]]
}

pub fn neg(d: P3) -> P3 {
    [-d[0], -d[1], -d[2]]
}

/// Direction du support d'un levier, d'un sceau ou d'une lanterne hitodama (bits 1 a 3).
pub fn attach_of(m: u8) -> P3 {
    ATTACH[(((m >> 1) & 7) as usize).min(5)]
}

pub fn attach_index(d: P3) -> u8 {
    ATTACH.iter().position(|a| *a == d).unwrap_or(0) as u8
}

/// Sens de sortie d'un relais ou d'une balance (bits 0 et 1).
pub fn facing4(m: u8) -> P3 {
    DIRS4[(m & 3) as usize]
}

/// Orientation d'un poussoir, d'un daruma ou d'un distributeur (bits 0 a 2).
pub fn facing6(m: u8) -> P3 {
    DIRS6[((m & 7) as usize).min(5)]
}

/// Indice dans DIRS4 de la direction horizontale dominante d'un vecteur.
pub fn index4(v: [f64; 3]) -> u8 {
    if v[0].abs() >= v[2].abs() {
        (v[0] < 0.0) as u8
    } else {
        2 + (v[2] < 0.0) as u8
    }
}

/// Indice dans DIRS6 de la direction dominante d'un vecteur.
pub fn index6(v: [f64; 3]) -> u8 {
    let (ax, ay, az) = (v[0].abs(), v[1].abs(), v[2].abs());
    if ay > ax && ay > az {
        2 + (v[1] < 0.0) as u8
    } else if ax >= az {
        (v[0] < 0.0) as u8
    } else {
        4 + (v[2] < 0.0) as u8
    }
}

/// Bloc qui peut etre charge et transmettre sa charge.
pub fn conductor(b: B) -> bool {
    // L'ampoule d'akagane ne conduit pas le ki (comme dans Minecraft).
    opaque(b) && !matches!(b, VOLT_BLOCK | PISTON | STICKY_PISTON | OBSERVER | EXPLOSIVE | ICE | HOPPER | TARGET | crate::chikuonki::CHIKUONKI | crate::kensa::KENSA) && !crate::copper::is_bulb(b) && !crate::blocks::is_chest(b)
}

/// Un fil de cuivre, la tringlerie d'un vieux temple : ce qui court au sol et se relie a ses pareils.
pub fn court(b: B) -> bool {
    matches!(b, WIRE | crate::apport::TRINGLERIE)
}

/// Liens d'un fil vers ses quatre cotes : 0 aucun, 1 a plat, 2 en montant sur le bloc voisin.
pub fn links(get: Get, p: P3) -> [u8; 4] {
    let mut out = [0u8; 4];
    let roof = conductor(get(add(p, UP)).0);
    let moi = if court(get(p).0) { get(p).0 } else { WIRE };
    for (k, d) in DIRS4.iter().enumerate() {
        let q = add(p, *d);
        let (b, m) = get(q);
        let side = b == moi
            || if moi == WIRE {
                match b {
                    // Les bornes d'une batterie, d'un panneau : a leurs deux bouts seulement.
                    VOLT_BLOCK => facing6(m) == *d || facing6(m) == neg(*d),
                    SUNDIAL => facing4(m) == *d || facing4(m) == neg(*d),
                    _ => crate::science::electrique(b),
                }
            } else {
                crate::science::contact(b)
            };
        if side || (!conductor(b) && get(add(q, DOWN)).0 == moi) {
            out[k] = 1;
        }
        if !roof && get(add(q, UP)).0 == moi {
            out[k] = 2;
        }
    }
    out
}

/// Ou pointent les bras d'un fil.
pub fn arms(get: Get, p: P3) -> [bool; 4] {
    pointed(links(get, p))
}

/// Cotes vers lesquels le fil pointe : seul, il forme une croix ; avec un seul lien, une ligne droite.
pub fn pointed(l: [u8; 4]) -> [bool; 4] {
    let mut on = [l[0] > 0, l[1] > 0, l[2] > 0, l[3] > 0];
    match on.iter().filter(|x| **x).count() {
        0 => on = [true; 4],
        1 => {
            let k = on.iter().position(|x| *x).unwrap_or(0);
            on[k ^ 1] = true;
        }
        _ => {}
    }
    on
}

/// Fils relies a celui-ci : a plat, une marche plus haut ou une marche plus bas.
pub fn wire_neighbors(get: Get, p: P3) -> Vec<P3> {
    let mut out = Vec::with_capacity(4);
    let roof = conductor(get(add(p, UP)).0);
    let moi = get(p).0;
    for d in DIRS4 {
        let q = add(p, d);
        let b = get(q).0;
        if b == moi {
            out.push(q);
            continue;
        }
        if !conductor(b) && get(add(q, DOWN)).0 == moi {
            out.push(add(q, DOWN));
        }
        if !roof && get(add(q, UP)).0 == moi {
            out.push(add(q, UP));
        }
    }
    out
}

/// Ce qui se manoeuvre en `q` pousse-t-il vers la direction `d` ? Rien de magique ici : un levier, un bouton, une dalle
/// touchent le mecanisme et le font jouer. Le courant, lui, est dans `science`.
pub fn emit_to(get: Get, q: P3, d: P3) -> u8 {
    let (b, m) = get(q);
    match b {
        LEVER | HOOK | STONE_PLATE | crate::tsuika::SUMI_PLATE if m & 1 == 1 => 15,
        _ if (is_button(b) || is_wood_plate(b)) && m & 1 == 1 => 15,
        LIGHT_PLATE | HEAVY_PLATE | TRAPPED_CHEST => m & 15,
        DETECTOR_RAIL if m & 8 != 0 => 15,
        // Le kendai bat quand on tourne sa page.
        KENDAI if m & crate::kendai::POWERED != 0 => 15,
        // Le telegraphe des portails qui recoit : 15 tout autour.
        crate::apport::TELEGRAPHE_PORTAILS if m & crate::usa::meubles::ALLUME != 0 => 15,
        // L'horloge de clocher a son heure : 15 tout autour.
        crate::apport::HORLOGE_CLOCHER if m & crate::suisse::horlogerie::SONNE != 0 => 15,
        // Le chikuonki qui joue : 15 tout autour.
        crate::chikuonki::CHIKUONKI => crate::chikuonki::signal(m),
        // Le kensa de depart bat au debut d'une epreuve (TestBlock).
        crate::kensa::KENSA => crate::kensa::signal(m),
        TARGET => m & 15,
        // Le mimi-goke eveille : la force de ce qu'il a entendu ; l'accorde, pas vers son entree (le cote de son
        // regard).
        crate::sasayaki::MIMI if crate::sasayaki::phase(m) == crate::sasayaki::ACTIVE => crate::sasayaki::power(m),
        crate::sasayaki::MIMI_CHOSEI if crate::sasayaki::phase(m) == crate::sasayaki::ACTIVE && DIRS4[crate::sasayaki::facing(m)] != d => crate::sasayaki::power(m),
        // La tringlerie tiree pousse tout ce qu'elle touche.
        crate::apport::TRINGLERIE if m & 1 == 1 => 15,
        // Le hiraishin frappe par la foudre donne 15 tout autour (LightningRodBlock).
        _ if m & 1 == 1 && crate::copper::is_rod(b) => 15,
        _ => 0,
    }
}

/// Cette emission charge-t-elle *fortement* un conducteur place en `q + d` ?
pub fn strong_to(get: Get, q: P3, d: P3) -> bool {
    let (b, m) = get(q);
    match b {
        LEVER | HOOK => attach_of(m) == d,
        _ if is_button(b) => attach_of(m) == d,
        DETECTOR_RAIL | TRAPPED_CHEST | KENDAI => d == DOWN,
        // Le mimi-goke charge fortement le bloc qui le porte.
        _ if crate::sasayaki::is_sensor(b) => d == DOWN,
        _ if is_plate(b) => d == DOWN,
        // La tringlerie traverse le bloc sur lequel elle court.
        crate::apport::TRINGLERIE => d == DOWN,
        // Le hiraishin charge fortement le bloc qui le porte.
        _ if crate::copper::is_rod(b) => attach_of(m) == d,
        _ => false,
    }
}

/// La tige d'un levier, d'un bouton, traverse le bloc qui le porte : sa force dans le bloc `c`.
pub fn level(get: Get, c: P3) -> u8 {
    DIRS6.iter().map(|e| (add(c, *e), neg(*e))).filter(|(q, d)| strong_to(get, *q, *d)).map(|(q, d)| emit_to(get, q, d)).max().unwrap_or(0)
}

/// Force qui arrive en `p` depuis son voisin dans la direction `e`.
pub fn input(get: Get, p: P3, e: P3) -> u8 {
    let q = add(p, e);
    if conductor(get(q).0) {
        level(get, q)
    } else {
        emit_to(get, q, neg(e))
    }
}

/// Force maximale recue par un mecanisme, toutes faces confondues.
pub fn powered(get: Get, p: P3) -> u8 {
    DIRS6.iter().map(|e| input(get, p, *e)).max().unwrap_or(0)
}


/// Ce que devient un bloc quand un poussoir karakuri le rencontre.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Push {
    /// Rien a pousser : la course s'arrete la.
    Empty,
    Move,
    /// Se detache et tombe en objet.
    Break,
    /// Bloque le poussoir.
    Fixed,
}

pub fn push_kind(b: B, m: u8) -> Push {
    match b {
        AIR | WATER | LAVA => Push::Empty,
        BEDROCK | OBSIDIAN | CHEST | TRAPPED_CHEST | YAKUEN | FURNACE | DROPPER | DISPENSER | ARTISAN | HOPPER | SUNDIAL | VOLT_BLOCK | SPAWNER | GATEWAY | ABYSS_PORTAL | ZENITH_PORTAL | PISTON_HEAD | crate::kekkai::KEKKAI | crate::hinagata::HINAGATA | crate::kumiki::KUMIKI | crate::kensa::KENSA | crate::kensa::SHIKEN => Push::Fixed,
        _ if crate::blocks::is_chest(b) || crate::portail::mene(b).is_some() => Push::Fixed,
        PISTON | STICKY_PISTON if m & 8 != 0 => Push::Fixed,
        // Feux d'artifice deja amorces.
        EXPLOSIVE if m != 0 => Push::Fixed,
        DOOR | IRON_DOOR | BED | CACTUS => Push::Break,
        _ if shape(b) != Shape::Cube => Push::Break,
        _ => Push::Move,
    }
}

/// Les blocs collants (le slime et le miel de Minecraft) entrainent leurs voisins ; le mochi et le mizuame
/// ne collent pas l'un a l'autre.
pub fn sticky(b: B) -> bool {
    matches!(b, MOCHI_BLOCK | MIZUAME_BLOCK)
}

/// Les blocs qu'un poussoir pousse sans pouvoir les tirer (la reaction `PUSH` de Minecraft : la terre cuite
/// emaillee) : ils avancent devant une file, mais ni un poussoir collant ni un bloc collant ne les entraine.
pub fn push_only(b: B) -> bool {
    crate::dyes::glazed_color(b).is_some()
}

fn stick(a: B, b: B) -> bool {
    !((a == MOCHI_BLOCK && b == MIZUAME_BLOCK) || (a == MIZUAME_BLOCK && b == MOCHI_BLOCK)) && (sticky(a) || sticky(b))
}

/// Blocs qu'un poussoir peut deplacer d'un coup.
pub const PUSH_LIMIT: usize = 12;

/// Ce qu'un poussoir deplace : les blocs qui bougent (d'une case dans le sens de la poussee), ceux qui se
/// detachent en objets.
#[derive(Debug, Default, PartialEq)]
pub struct Moved {
    pub push: Vec<P3>,
    pub destroy: Vec<P3>,
}

/// Les blocs que deplace le poussoir en `piston`, en partant de `start`, dans le sens `d` (le
/// PistonStructureResolver de Minecraft) : une file de blocs, plus tout ce que les blocs collants
/// entrainent sur les cotes ; douze au plus. None : c'est bloque (en sortant) ou trop lourd.
pub fn resolve(get: Get, piston: P3, start: P3, d: P3, extending: bool) -> Option<Moved> {
    let (b, m) = get(start);
    match push_kind(b, m) {
        Push::Empty => return Some(Moved::default()),
        Push::Break => return Some(if extending { Moved { push: Vec::new(), destroy: vec![start] } } else { Moved::default() }),
        Push::Fixed => return if extending { None } else { Some(Moved::default()) },
        // Un poussoir collant qui se retire ne ramene pas un bloc qui ne se tire pas.
        Push::Move if !extending && push_only(b) => return Some(Moved::default()),
        Push::Move => {}
    }
    let mut r = Resolver { get, piston, d, push: Vec::new(), destroy: Vec::new() };
    if !r.line(start, true) {
        return None;
    }
    let mut i = 0;
    while i < r.push.len() {
        let p = r.push[i];
        if sticky(get(p).0) && !r.branch(p) {
            return None;
        }
        i += 1;
    }
    Some(Moved { push: r.push, destroy: r.destroy })
}

struct Resolver<'a> {
    get: Get<'a>,
    piston: P3,
    d: P3,
    push: Vec<P3>,
    destroy: Vec<P3>,
}

fn add_n(p: P3, d: P3, n: i32) -> P3 {
    [p[0] + d[0] * n, p[1] + d[1] * n, p[2] + d[2] * n]
}

impl Resolver<'_> {
    fn kind(&self, p: P3) -> Push {
        if p == self.piston || p[1] < 1 || p[1] >= crate::chunk::H as i32 {
            return Push::Fixed;
        }
        let (b, m) = (self.get)(p);
        push_kind(b, m)
    }

    /// Ajoute la file qui passe par `from` : ce qui colle derriere, puis tout ce qui est devant. `along` : la file
    /// est prise dans le sens de la poussee (sinon par le cote d'un bloc collant, qui n'entraine pas un bloc qui
    /// ne se tire pas).
    fn line(&mut self, from: P3, along: bool) -> bool {
        if self.kind(from) != Push::Move || self.push.contains(&from) || (!along && push_only((self.get)(from).0)) {
            return true;
        }
        let back = neg(self.d);
        let mut i: i32 = 1;
        if i as usize + self.push.len() > PUSH_LIMIT {
            return false;
        }
        let mut prev = (self.get)(from).0;
        while sticky(prev) {
            let q = add_n(from, back, i);
            let qb = (self.get)(q).0;
            if self.kind(q) != Push::Move || !stick(prev, qb) || push_only(qb) {
                break;
            }
            i += 1;
            if i as usize + self.push.len() > PUSH_LIMIT {
                return false;
            }
            prev = qb;
        }
        let mut added = 0;
        for k in (0..i).rev() {
            self.push.push(add_n(from, back, k));
            added += 1;
        }
        let mut l = 1;
        loop {
            let q = add_n(from, self.d, l);
            if let Some(idx) = self.push.iter().position(|x| *x == q) {
                // On rejoint une file deja prise : ses blocs collants entrainent aussi leurs voisins.
                for n in 0..=(idx + added).min(self.push.len() - 1) {
                    let p = self.push[n];
                    if sticky((self.get)(p).0) && !self.branch(p) {
                        return false;
                    }
                }
                return true;
            }
            match self.kind(q) {
                Push::Empty => return true,
                Push::Fixed => return false,
                Push::Break => {
                    self.destroy.push(q);
                    return true;
                }
                Push::Move => {
                    if self.push.len() >= PUSH_LIMIT {
                        return false;
                    }
                    self.push.push(q);
                    added += 1;
                    l += 1;
                }
            }
        }
    }

    /// Un bloc collant entraine ses voisins de cote (pas ceux de l'axe de la poussee).
    fn branch(&mut self, from: P3) -> bool {
        let fb = (self.get)(from).0;
        for e in DIRS6 {
            if e[0] * self.d[0] != 0 || e[1] * self.d[1] != 0 || e[2] * self.d[2] != 0 {
                continue;
            }
            let q = add(from, e);
            let qb = (self.get)(q).0;
            if stick(qb, fb) && !self.line(q, false) {
                return false;
            }
        }
        true
    }
}

/// Le remplissage d'un conteneur : 0 s'il est vide, sinon de 1 a 15 (un wagon vide roule plus loin).
pub fn fullness(slots: &[crate::items::Slot]) -> u8 {
    if slots.is_empty() {
        return 0;
    }
    let sum: f32 = slots.iter().flatten().map(|s| s.n as f32 / crate::items::max_stack(s.id) as f32).sum();
    if sum <= 0.0 {
        0
    } else {
        (1.0 + sum / slots.len() as f32 * 14.0).floor() as u8
    }
}

/// Les trois sortes de rails.
pub fn is_rail(b: B) -> bool {
    matches!(b, RAIL | POWERED_RAIL | DETECTOR_RAIL | ACTIVATOR_RAIL)
}

/// Bit d'un rail droit en pente (bit 4), et de son sens (bit 5 : il monte vers le cote negatif de son axe).
pub const RAIL_UP: u8 = 16;
pub const RAIL_UP_NEG: u8 = 32;

/// Le sens dans lequel un rail en pente monte, s'il est en pente.
pub fn rail_rise(m: u8) -> Option<P3> {
    if m & RAIL_UP == 0 || m & 7 >= 2 {
        return None;
    }
    let s = if m & RAIL_UP_NEG != 0 { -1 } else { 1 };
    Some(if m & 7 == 0 { [s, 0, 0] } else { [0, 0, s] })
}

/// Les deux bouts d'un rail selon sa forme (bits 0 a 2) : droit en X, droit en Z, puis les quatre virages.
pub fn rail_dirs(m: u8) -> [P3; 2] {
    match m & 7 {
        0 => [[1, 0, 0], [-1, 0, 0]],
        1 => [[0, 0, 1], [0, 0, -1]],
        2 => [[1, 0, 0], [0, 0, 1]],
        3 => [[1, 0, 0], [0, 0, -1]],
        4 => [[-1, 0, 0], [0, 0, 1]],
        _ => [[-1, 0, 0], [0, 0, -1]],
    }
}

/// Forme que prend un rail d'apres ses voisins ; seul le rail simple sait tourner.
pub fn rail_shape(get: Get, p: P3) -> u8 {
    let (b, m) = get(p);
    // Un rail se raccorde a ses voisins du meme niveau, et a ceux d'un niveau plus haut ou plus bas (les pentes).
    let near = |d: &P3, dy: i32| is_rail(get([p[0] + d[0], p[1] + dy, p[2] + d[2]]).0);
    let n: Vec<bool> = DIRS4.iter().map(|d| near(d, 0) || near(d, 1) || near(d, -1)).collect();
    let flat = rail_shape_flat(b, m, &n);
    // Un rail droit monte vers un rail plus haut d'un cran, comme RailState de Minecraft.
    match flat {
        0 if near(&[1, 0, 0], 1) => RAIL_UP,
        0 if near(&[-1, 0, 0], 1) => RAIL_UP | RAIL_UP_NEG,
        1 if near(&[0, 0, 1], 1) => 1 | RAIL_UP,
        1 if near(&[0, 0, -1], 1) => 1 | RAIL_UP | RAIL_UP_NEG,
        s => s,
    }
}

/// La forme a plat d'un rail (droit ou virage) d'apres les cotes ou il a des voisins.
fn rail_shape_flat(b: B, m: u8, n: &[bool]) -> u8 {
    let (xs, zs) = (n[0] || n[1], n[2] || n[3]);
    let cur = if m & 7 < 2 { m & 7 } else { 0 };
    if b == RAIL && xs && zs && !(n[0] && n[1]) && !(n[2] && n[3]) {
        match (n[0], n[2]) {
            (true, true) => 2,
            (true, false) => 3,
            (false, true) => 4,
            (false, false) => 5,
        }
    } else if xs && !zs {
        0
    } else if zs && !xs {
        1
    } else if b == RAIL && !xs && !zs && m & 7 >= 2 {
        m & 7
    } else {
        cur
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn world(cells: &[(P3, B, u8)]) -> HashMap<P3, (B, u8)> {
        cells.iter().map(|(p, b, m)| (*p, (*b, *m))).collect()
    }

    #[test]
    fn wire_shapes() {
        // Un fil seul forme une croix ; avec un voisin, une ligne.
        let w = world(&[([0, 1, 0], WIRE, 0)]);
        let get = |p: P3| w.get(&p).copied().unwrap_or((AIR, 0));
        assert_eq!(pointed(links(&get, [0, 1, 0])), [true; 4]);
        let w = world(&[([0, 1, 0], WIRE, 0), ([1, 1, 0], WIRE, 0)]);
        let get = |p: P3| w.get(&p).copied().unwrap_or((AIR, 0));
        assert_eq!(pointed(links(&get, [0, 1, 0])), [true, true, false, false]);
        // Un fil une marche plus haut se relie, sauf si un conducteur couvre le fil du bas.
        let mut w = world(&[([0, 1, 0], WIRE, 0), ([1, 1, 0], STONE, 0), ([1, 2, 0], WIRE, 0)]);
        {
            let get = |p: P3| w.get(&p).copied().unwrap_or((AIR, 0));
            assert_eq!(links(&get, [0, 1, 0])[0], 2);
            assert_eq!(wire_neighbors(&get, [0, 1, 0]), vec![[1, 2, 0]]);
            assert_eq!(wire_neighbors(&get, [1, 2, 0]), vec![[0, 1, 0]]);
        }
        w.insert([0, 2, 0], (STONE, 0));
        let get = |p: P3| w.get(&p).copied().unwrap_or((AIR, 0));
        assert!(wire_neighbors(&get, [0, 1, 0]).is_empty());
    }

    #[test]
    fn un_levier_pousse_a_travers_son_bloc() {
        // Un levier accroche au sommet d'une pierre : la porte d'a cote le sent, par la pierre.
        let w = world(&[([0, 1, 0], STONE, 0), ([0, 2, 0], LEVER, attach_index([0, -1, 0]) << 1 | 1), ([1, 1, 0], DOOR, 0), ([1, 2, 0], DOOR, DOOR_UPPER), ([5, 1, 0], DOOR, 0), ([5, 1, 1], WIRE, 15)]);
        let get = |p: P3| w.get(&p).copied().unwrap_or((AIR, 0));
        assert_eq!((level(&get, [0, 1, 0]), powered(&get, [1, 1, 0]), powered(&get, [1, 2, 0])), (15, 15, 15));
        // Un fil ne pousse rien : il lui faut un vrai courant.
        assert_eq!(powered(&get, [5, 1, 0]), 0);
        // La tringlerie tiree, si, et au travers du bloc ou elle court.
        let w = world(&[([0, 1, 0], crate::apport::TRINGLERIE, 1), ([0, 0, 0], STONE, 0), ([1, 0, 0], PISTON, 0), ([1, 1, 0], PISTON, 0)]);
        let get = |p: P3| w.get(&p).copied().unwrap_or((AIR, 0));
        assert_eq!((powered(&get, [1, 0, 0]), powered(&get, [1, 1, 0])), (15, 15));
    }

    /// D5f : le carreau d'Arita (la terre cuite emaillee) se pousse, mais ne se tire pas et ne colle pas.
    #[test]
    fn glazed_tiles_push_but_never_pull() {
        let tile = crate::dyes::glazed(crate::dyes::BLUE);
        let piston = [0, 1, 0];
        let east = [1, 0, 0];
        // Pousse : le carreau avance, seul ou derriere une pierre.
        let w = world(&[([1, 1, 0], tile, 0)]);
        let get = |p: P3| w.get(&p).copied().unwrap_or((AIR, 0));
        assert_eq!(resolve(&get, piston, [1, 1, 0], east, true), Some(Moved { push: vec![[1, 1, 0]], destroy: vec![] }));
        let w = world(&[([1, 1, 0], STONE, 0), ([2, 1, 0], tile, 0)]);
        let get = |p: P3| w.get(&p).copied().unwrap_or((AIR, 0));
        assert_eq!(resolve(&get, piston, [1, 1, 0], east, true).map(|m| m.push), Some(vec![[1, 1, 0], [2, 1, 0]]));
        // Tire (un poussoir collant se retire) : le carreau reste ou il est, une pierre suivrait.
        let w = world(&[([2, 1, 0], tile, 0)]);
        let get = |p: P3| w.get(&p).copied().unwrap_or((AIR, 0));
        assert_eq!(resolve(&get, piston, [2, 1, 0], neg(east), false), Some(Moved::default()));
        let w = world(&[([2, 1, 0], STONE, 0)]);
        let get = |p: P3| w.get(&p).copied().unwrap_or((AIR, 0));
        assert_eq!(resolve(&get, piston, [2, 1, 0], neg(east), false).map(|m| m.push), Some(vec![[2, 1, 0]]));
        // Un bloc de mochi pousse n'entraine ni le carreau colle a son flanc, ni celui qui est derriere lui ; la
        // pierre a cote, si. Devant lui, le carreau est pousse comme les autres.
        let w = world(&[([1, 1, 0], MOCHI_BLOCK, 0), ([1, 2, 0], tile, 0), ([1, 1, 1], STONE, 0), ([2, 1, 0], tile, 0)]);
        let get = |p: P3| w.get(&p).copied().unwrap_or((AIR, 0));
        let moved = resolve(&get, piston, [1, 1, 0], east, true).unwrap();
        assert!(moved.push.contains(&[1, 1, 0]) && moved.push.contains(&[1, 1, 1]) && moved.push.contains(&[2, 1, 0]));
        assert!(!moved.push.contains(&[1, 2, 0]), "le carreau pose sur le mochi ne suit pas");
        let w = world(&[([2, 1, 0], MOCHI_BLOCK, 0), ([3, 1, 0], tile, 0), ([2, 2, 0], tile, 0)]);
        let get = |p: P3| w.get(&p).copied().unwrap_or((AIR, 0));
        assert_eq!(resolve(&get, piston, [2, 1, 0], neg(east), false).map(|m| m.push), Some(vec![[2, 1, 0]]), "le mochi revient seul");
        assert!(push_only(tile) && !push_only(STONE) && !push_only(crate::dyes::terracotta(crate::dyes::BLUE)));
    }

    #[test]
    fn container_reading() {
        use crate::items::Stack;
        let mut slots = vec![None; 27];
        assert_eq!(fullness(&slots), 0);
        slots[0] = Some(Stack::new(DIRT as crate::items::Id, 1));
        assert_eq!(fullness(&slots), 1);
        for s in slots.iter_mut() {
            *s = Some(Stack::new(DIRT as crate::items::Id, 64));
        }
        assert_eq!(fullness(&slots), 15);
    }
}
