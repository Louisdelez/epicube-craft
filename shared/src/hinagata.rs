//! Le hinagata, le bloc de modele, et le kuhaku, la case vide (StructureBlock, StructureBlockEntity,
//! StructureVoidBlock et StructureTemplate de Minecraft 26.3) :
//! - deux blocs du createur : le hinagata ne se pose et ne s'ouvre qu'en creatif ; il ne se casse pas hors du
//!   creatif (durete -1, resistance 3 600 000) ; ni l'un ni l'autre ne laisse rien ;
//! - le hinagata a quatre modes : « Garder » (il garde le modele d'une region sous un nom), « Charger » (il le pose),
//!   « Coin » (il marque un coin pour la detection) et « Donnee » (il porte un texte pour les generateurs) ;
//! - sa region part de son decalage (de -48 a 48 sur chaque axe ; 0, 1, 0 quand on le pose) et a sa taille (de 0 a 48) ;
//!   « Detecter » la cale entre les hinagata en mode Coin du meme nom, a 80 blocs au plus : l'interieur de leur boite ;
//! - le modele garde chaque case de la region, l'air compris, sauf les kuhaku ; les creatures si on le demande ;
//!   chargee, une region d'une autre taille ne fait d'abord que prendre la taille du modele ; le chargement suit le
//!   miroir (gauche-droite : les z ; avant-arriere : les x), puis la rotation (quarts de tour horaires autour de
//!   l'origine de la region), l'integrite (chaque bloc garde a cette chance, tiree de la graine, 0 : au hasard) ;
//! - le ki qui arrive declenche le mode : Garder garde (sans ecrire sur le disque), Charger pose si la taille est la
//!   bonne ; Coin et Donnee ne font rien ;
//! - le kuhaku ne se voit pas, ne retient rien, ne laisse rien, se casse d'un coup et se remplace en posant ; on vise son
//!   petit cube du milieu.
use crate::blocks::B;
use crate::signal::{DIRS4, DIRS6};

/// Le hinagata, apres l'akari ; le kuhaku.
pub const HINAGATA: B = crate::kekkai::END;
pub const KUHAKU: B = HINAGATA + 1;
/// Fin (exclue).
pub const END: B = HINAGATA + 2;

/// Les modes (bits 0 et 1 de la meta) ; le bit 2 retient le ki.
pub const SAVE: u8 = 0;
pub const LOAD: u8 = 1;
pub const CORNER: u8 = 2;
pub const DATA: u8 = 3;
pub const POWERED: u8 = 4;
pub const MODES: [&str; 4] = ["Garder", "Charger", "Coin", "Donnée"];

/// Les bornes de la region, et la portee de la detection des coins.
pub const MAX_SIZE: i32 = 48;
pub const MAX_OFFSET: i32 = 48;
pub const CORNER_RANGE: i32 = 80;
/// La longueur d'un nom et d'un texte de donnee.
pub const MAX_NAME: usize = 128;

/// Le petit cube vise d'un kuhaku (StructureVoidBlock.SHAPE : de 5 a 11 seiziemes).
pub const VOID_BOX: [f32; 6] = [0.3125, 0.3125, 0.3125, 0.6875, 0.6875, 0.6875];

/// Les miroirs (Mirror) : aucun, gauche-droite (les z), avant-arriere (les x).
pub const MIRRORS: [&str; 3] = ["Aucun", "Gauche-droite", "Avant-arrière"];
/// Les rotations, en quarts de tour horaires.
pub const ROTATIONS: [&str; 4] = ["0°", "90°", "180°", "270°"];

pub fn is(b: B) -> bool {
    (HINAGATA..END).contains(&b)
}

pub fn mode(m: u8) -> u8 {
    m & 3
}

/// Ce qu'un hinagata porte (les champs de StructureBlockEntity), ecrit en texte sur sa case.
#[derive(Clone, Debug, PartialEq)]
pub struct Data {
    pub name: String,
    pub author: String,
    /// Le texte du mode Donnee.
    pub data: String,
    pub offset: [i32; 3],
    pub size: [i32; 3],
    pub mirror: u8,
    pub rotation: u8,
    /// Garder et poser les creatures (le contraire de ignoreEntities).
    pub entities: bool,
    pub integrity: f32,
    pub seed: i64,
    /// Montrer l'air et les kuhaku de la region ; montrer sa boite.
    pub show_air: bool,
    pub show_box: bool,
    /// Poser les blocs tels quels, sans qu'ils se reajustent a leurs voisins.
    pub strict: bool,
}

impl Default for Data {
    fn default() -> Data {
        Data { name: String::new(), author: String::new(), data: String::new(), offset: [0, 1, 0], size: [0; 3], mirror: 0, rotation: 0, entities: false, integrity: 1.0, seed: 0, show_air: false, show_box: true, strict: false }
    }
}

fn three(v: &str) -> Option<[i32; 3]> {
    let mut it = v.split(',').map(|x| x.trim().parse::<i32>().ok());
    Some([it.next()??, it.next()??, it.next()??])
}

impl Data {
    /// Le texte garde sur la case : une ligne par champ.
    pub fn encode(&self) -> String {
        let clean = |s: &str| s.replace(['\n', '\r'], " ");
        format!(
            "nom={}\nauteur={}\ndonnee={}\ndecalage={},{},{}\ntaille={},{},{}\nmiroir={}\nrotation={}\ncreatures={}\nintegrite={}\ngraine={}\nair={}\nboite={}\nstrict={}",
            clean(&self.name),
            clean(&self.author),
            clean(&self.data),
            self.offset[0],
            self.offset[1],
            self.offset[2],
            self.size[0],
            self.size[1],
            self.size[2],
            self.mirror,
            self.rotation,
            self.entities as u8,
            self.integrity,
            self.seed,
            self.show_air as u8,
            self.show_box as u8,
            self.strict as u8
        )
    }

    /// Relit ce texte ; ce qui manque ou ne se lit pas garde sa valeur de depart. Le resultat est borne.
    pub fn decode(text: &str) -> Data {
        let mut d = Data::default();
        for line in text.lines() {
            let Some((k, v)) = line.split_once('=') else { continue };
            match k {
                "nom" => d.name = v.to_string(),
                "auteur" => d.author = v.to_string(),
                "donnee" => d.data = v.to_string(),
                "decalage" => d.offset = three(v).unwrap_or(d.offset),
                "taille" => d.size = three(v).unwrap_or(d.size),
                "miroir" => d.mirror = v.parse().unwrap_or(0),
                "rotation" => d.rotation = v.parse().unwrap_or(0),
                "creatures" => d.entities = v == "1",
                "integrite" => d.integrity = v.parse().unwrap_or(1.0),
                "graine" => d.seed = v.parse().unwrap_or(0),
                "air" => d.show_air = v == "1",
                "boite" => d.show_box = v == "1",
                "strict" => d.strict = v == "1",
                _ => {}
            }
        }
        d.clamped()
    }

    /// Les bornes de Minecraft : decalage de -48 a 48, taille de 0 a 48, integrite de 0 a 1.
    pub fn clamped(mut self) -> Data {
        self.offset = self.offset.map(|v| v.clamp(-MAX_OFFSET, MAX_OFFSET));
        self.size = self.size.map(|v| v.clamp(0, MAX_SIZE));
        self.mirror = self.mirror.min(2);
        self.rotation &= 3;
        self.integrity = if self.integrity.is_finite() { self.integrity.clamp(0.0, 1.0) } else { 1.0 };
        self.name.truncate(MAX_NAME);
        self.data.truncate(MAX_NAME);
        self
    }

    /// L'origine de la region pour un hinagata en `pos`.
    pub fn origin(&self, pos: [i32; 3]) -> [i32; 3] {
        [pos[0] + self.offset[0], pos[1] + self.offset[1], pos[2] + self.offset[2]]
    }
}

/// Un nom de modele valable (ResourceLocation) : un espace de noms facultatif suivi de « : », puis un chemin ; des
/// minuscules, chiffres, « _ », « - », « . », et des « / » dans le chemin ; pas de partie vide ni « .. ».
pub fn valid_name(name: &str) -> bool {
    let (ns, path) = name.split_once(':').unwrap_or(("", name));
    let ok = |c: char, slash: bool| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '_' | '-' | '.') || (slash && c == '/');
    !path.is_empty() && name.len() <= MAX_NAME && ns.chars().all(|c| ok(c, false)) && path.chars().all(|c| ok(c, true)) && path.split('/').all(|p| !p.is_empty() && p != "." && p != "..")
}

/// Le nom complet : « epicube: » s'il n'y a pas d'espace de noms.
pub fn full_name(name: &str) -> String {
    if name.contains(':') {
        name.to_string()
    } else {
        format!("epicube:{name}")
    }
}

/// Une case de la region, transformee : le miroir, puis la rotation, autour de l'origine (StructureTemplate.transform).
pub fn transform(p: [i32; 3], mirror: u8, rotation: u8) -> [i32; 3] {
    let [mut x, y, mut z] = p;
    match mirror {
        1 => z = -z,
        2 => x = -x,
        _ => {}
    }
    for _ in 0..rotation & 3 {
        (x, z) = (-z, x);
    }
    [x, y, z]
}

/// La boite (coin bas, coin haut exclu) d'une region de cette taille posee en `origin` avec ce miroir et cette rotation.
pub fn placed_box(origin: [i32; 3], size: [i32; 3], mirror: u8, rotation: u8) -> ([i32; 3], [i32; 3]) {
    if size.iter().any(|v| *v <= 0) {
        return (origin, origin);
    }
    let far = transform([size[0] - 1, size[1] - 1, size[2] - 1], mirror, rotation);
    let lo = std::array::from_fn(|a| origin[a] + far[a].min(0));
    let hi = std::array::from_fn(|a| origin[a] + far[a].max(0) + 1);
    (lo, hi)
}

/// La region calee entre des coins (StructureBlockEntity.detectSize) : la boite des coins trouves (et du hinagata s'il
/// n'y en a qu'un) ; son interieur, s'il fait plus d'une case sur chaque axe. Rend (decalage, taille).
pub fn detect(pos: [i32; 3], corners: &[[i32; 3]]) -> Option<([i32; 3], [i32; 3])> {
    let first = *corners.first()?;
    let (mut lo, mut hi) = (first, first);
    let mut take = |p: [i32; 3]| {
        for a in 0..3 {
            lo[a] = lo[a].min(p[a]);
            hi[a] = hi[a].max(p[a]);
        }
    };
    corners.iter().for_each(|c| take(*c));
    if corners.len() == 1 {
        take(pos);
    }
    let span: [i32; 3] = std::array::from_fn(|a| hi[a] - lo[a]);
    if span.iter().all(|s| *s > 1) {
        Some((std::array::from_fn(|a| lo[a] - pos[a] + 1), span.map(|s| (s - 1).min(MAX_SIZE))))
    } else {
        None
    }
}

/// Une direction transformee.
pub fn turn_dir(d: [i32; 3], mirror: u8, rotation: u8) -> [i32; 3] {
    transform(d, mirror, rotation)
}

/// Un indice de `signal::DIRS4`, transforme.
pub fn turn4(i: u8, mirror: u8, rotation: u8) -> u8 {
    let d = turn_dir(DIRS4[(i & 3) as usize], mirror, rotation);
    DIRS4.iter().position(|q| *q == d).unwrap_or(0) as u8
}

/// Un indice de `signal::DIRS6`, transforme.
pub fn turn6(i: u8, mirror: u8, rotation: u8) -> u8 {
    let d = turn_dir(DIRS6[(i.min(5)) as usize], mirror, rotation);
    DIRS6.iter().position(|q| *q == d).unwrap_or(0) as u8
}

/// Un sens sur seize (panneaux et nobori debout), transforme : le miroir des x le retourne, celui des z le renverse,
/// chaque quart de tour horaire en retire quatre.
pub fn turn16(r: u8, mirror: u8, rotation: u8) -> u8 {
    let r = match mirror {
        1 => (8 + 16 - (r & 15)) & 15,
        2 => (16 - (r & 15)) & 15,
        _ => r & 15,
    };
    (r + 16 * 4 - 4 * (rotation & 3)) & 15
}

/// Remplace les bits `mask << shift` d'une meta par un indice transforme de DIRS4.
fn field4(m: u8, shift: u8, mirror: u8, rotation: u8) -> u8 {
    let f = (m >> shift) & 3;
    (m & !(3 << shift)) | turn4(f, mirror, rotation) << shift
}

/// La meta d'un bloc pose avec ce miroir et cette rotation (BlockState.mirror puis rotate) : les blocs tournes vers un
/// cote, ceux qui pendent a un mur, les axes des troncs et des chaines, les panneaux et les nobori.
pub fn turn_meta(b: B, m: u8, mirror: u8, rotation: u8) -> u8 {
    use crate::blocks::*;
    if mirror == 0 && rotation & 3 == 0 {
        return m;
    }
    if b == crate::kumiki::KUMIKI {
        return crate::kumiki::turn(m, mirror, rotation);
    }
    let odd = rotation & 1 == 1;
    let swap_axis = |m: u8| if odd { (m & !3) | [0, 2, 1, 3][(m & 3) as usize] } else { m };
    match shape(b) {
        Shape::Stairs => return field4(m, 0, mirror, rotation),
        Shape::Door => {
            let m = field4(m, DOOR_FACING, mirror, rotation);
            return if mirror != 0 { m ^ DOOR_HINGE } else { m };
        }
        Shape::Trapdoor | Shape::Gate => return field4(m, DOOR_FACING, mirror, rotation),
        _ => {}
    }
    if let Some(form) = crate::woods::form(b) {
        match form {
            crate::woods::WALL_SIGN | crate::woods::WALL_EMA => return field4(m, 0, mirror, rotation),
            crate::woods::SIGN | crate::woods::EMA => return (m & !15) | turn16(m, mirror, rotation),
            _ => {}
        }
    }
    if crate::dyes::wall_banner_color(b).is_some() {
        return field4(m, 0, mirror, rotation);
    }
    if is_banner(b) {
        return (m & !15) | turn16(m, mirror, rotation);
    }
    // Ce qui pend a un support (bits 1 a 3, l'ordre de `signal::ATTACH`) : seuls les murs tournent.
    let attached = matches!(b, SIGTORCH | LEVER | HOOK | ROPE_LADDER | TORCH | COPPER_TORCH | crate::tamashii::TORCH) || is_button(b) || crate::copper::is_rod(b);
    if attached {
        let a = (m >> 1) & 7;
        return if (1..=4).contains(&a) { (m & !(7 << 1)) | (turn4(a - 1, mirror, rotation) + 1) << 1 } else { m };
    }
    // La liane : chacune de ses faces de cote tourne (bits 0 a 3, l'ordre de `signal::DIRS4`) ; le dessus reste.
    if b == TSUTA {
        let sides = (0..4u8).filter(|k| m & (1 << k) != 0).fold(0, |acc, k| acc | 1 << turn4(k, mirror, rotation));
        return (m & !15) | sides;
    }
    let six = matches!(b, crate::blocks::TARU | PISTON | STICKY_PISTON | PISTON_HEAD | DROPPER | DISPENSER | ARTISAN | OBSERVER) || crate::jubako::is(b);
    if six {
        return (m & !7) | turn6(m & 7, mirror, rotation);
    }
    // Les cristaux et la tokonoma : 0 en haut, 1 en bas, puis les quatre cotes.
    if crate::suisho::is_crystal(b) || crate::tokonoma::is(b) {
        let k = m & 7;
        return if k >= 2 { (m & !7) | (turn4(k - 2, mirror, rotation) + 2) } else { m };
    }
    if crate::woods::is_pillar(b) || b == DORO_NE || b == WARA || crate::ishi::is_pillar(b) || crate::tsuika::is_froglight(b) || b == BASALT || is_chain(b) {
        return swap_axis(m);
    }
    if b == TATAMI {
        return if odd { m ^ 1 } else { m };
    }
    if is_bed(b) || crate::woods::is_shelf(b) || crate::dyes::glazed_color(b).is_some() || crate::copper::form(b) == Some(crate::copper::STATUE) {
        return field4(m, 0, mirror, rotation);
    }
    if matches!(b, ISHIKIRI | BEE_NEST | BEEHIVE | CARVED_KABOCHA | KABOCHA_LANTERN | REPEATER | COMPARATOR | KAKAO | KENDAI | AKITABUKI) || b == crate::haniwa::HANIWA || b == crate::shiren::HOKO {
        return field4(m, 0, mirror, rotation);
    }
    if segmented(b) {
        return field4(m, 2, mirror, rotation);
    }
    if b == SHODANA || b == crate::sasayaki::MIMI_CHOSEI {
        return field4(m, 6, mirror, rotation);
    }
    if crate::apport::poste_de(b) || crate::apport::genre(b) == Some(crate::apport::Genre::Meuble) {
        return field4(m, 0, mirror, rotation);
    }
    if crate::apport::machine_de(b) {
        return (m & !6) | (crate::ro::meta(field4(crate::ro::facing(m) as u8, 0, mirror, rotation) as usize, false) & 6);
    }
    if is_chest(b) || b == crate::shinbitsu::SHINBITSU {
        return field4(m, 4, mirror, rotation);
    }
    if crate::ro::is_oven(b) {
        // La facade est gardee « a l'envers » (indice ^ 2), aux bits 1 et 2.
        let f = ((m >> 1) & 3) ^ 2;
        return (m & !(3 << 1)) | ((turn4(f, mirror, rotation) ^ 2) & 3) << 1;
    }
    m
}

/// L'integrite : ce bloc est-il pose ? (BlockRotProcessor : un tirage par bloc.)
pub fn kept(integrity: f32, draw: f32) -> bool {
    integrity >= 1.0 || draw <= integrity
}

/// Comme `turn_meta`, d'une face de la Terre a l'autre : les rails y tournent aussi, leurs deux bouts et leur pente. Les
/// batiments des pays, poses avant que les rails sachent tourner, restent comme ils sont.
pub fn turn_couture(b: B, m: u8, rotation: u8) -> u8 {
    use crate::signal::{is_rail, rail_dirs, rail_rise, RAIL_UP_NEG};
    if !is_rail(b) {
        return turn_meta(b, m, 0, rotation);
    }
    let d = rail_dirs(m).map(|d| turn_dir(d, 0, rotation));
    let forme = (0..6u8).find(|f| { let e = rail_dirs(*f); e == d || [e[1], e[0]] == d }).unwrap_or(m & 7);
    let neg = rail_rise(m).is_some_and(|d| turn_dir(d, 0, rotation).iter().sum::<i32>() < 0);
    (m & !(7 | RAIL_UP_NEG)) | forme | if neg { RAIL_UP_NEG } else { 0 }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::blocks;
    use crate::items as it;

    /// D17c : les deux blocs du createur, les donnees et leurs bornes, les noms, la detection des coins, les
    /// transformations et les metas tournees.
    #[test]
    fn the_hinagata_keeps_its_model_and_turns_it() {
        assert!(it::break_time(HINAGATA, None).is_none());
        let mut rng = crate::util::Rng::new(1);
        assert!(it::drops(HINAGATA, 0, &mut rng).is_empty() && it::drops(KUHAKU, 0, &mut rng).is_empty());
        assert!(it::replaceable(KUHAKU) && !blocks::solid(KUHAKU, 0) && blocks::solid(HINAGATA, 0));
        assert!(blocks::boxes(KUHAKU, 0, true, |_, _| blocks::AIR).is_empty());
        assert_eq!((it::name(HINAGATA as it::Id), it::name(KUHAKU as it::Id)), ("Hinagata".to_string(), "Kūhaku".to_string()));
        assert_eq!(crate::signal::push_kind(HINAGATA, 0), crate::signal::Push::Fixed);
        // Les donnees : aller-retour, bornes, valeurs de depart.
        let d = Data { name: "jardin/torii".into(), data: "coffre".into(), offset: [3, -60, 0], size: [5, 99, 2], integrity: 0.5, seed: -7, rotation: 3, mirror: 2, entities: true, ..Default::default() };
        let back = Data::decode(&d.encode());
        assert_eq!((back.offset, back.size, back.integrity, back.seed, back.rotation, back.mirror, back.entities), ([3, -48, 0], [5, 48, 2], 0.5, -7, 3, 2, true));
        assert_eq!((Data::decode("").offset, Data::decode("").show_box, Data::decode("").integrity), ([0, 1, 0], true, 1.0));
        // Les noms.
        assert!(valid_name("jardin/torii") && valid_name("epicube:a_b-c.d") && !valid_name("A") && !valid_name("a/../b") && !valid_name("") && !valid_name("a:b:c"));
        assert_eq!(full_name("torii"), "epicube:torii");
        // Deux coins : l'interieur de leur boite ; un seul : avec le hinagata ; trop plat : rien.
        assert_eq!(detect([0, 0, 0], &[[2, 1, 2], [7, 6, 9]]), Some(([3, 2, 3], [4, 4, 6])));
        assert_eq!(detect([0, 0, 0], &[[4, 4, 4]]), Some(([1, 1, 1], [3, 3, 3])));
        assert_eq!(detect([0, 0, 0], &[[1, 5, 5]]), None);
        // Le quart de tour horaire : +x vers +z ; le miroir gauche-droite renverse les z.
        assert_eq!(transform([1, 2, 0], 0, 1), [0, 2, 1]);
        assert_eq!(transform([0, 0, 3], 1, 0), [0, 0, -3]);
        assert_eq!(placed_box([10, 0, 10], [3, 2, 1], 0, 1), ([10, 0, 10], [11, 2, 13]));
        assert_eq!((turn4(0, 0, 1), turn4(2, 0, 1), turn6(2, 0, 1), turn6(5, 0, 1)), (2, 1, 2, 0));
        // Les panneaux debout : le regard tourne avec eux.
        for r in 0..16u8 {
            let yaw = r as f64 * std::f64::consts::TAU / 16.0;
            let v = [yaw.sin(), yaw.cos()];
            let w = turn16(r, 0, 1) as f64 * std::f64::consts::TAU / 16.0;
            assert!((w.sin() + v[1]).abs() < 1e-9 && (w.cos() - v[0]).abs() < 1e-9, "{r}");
            assert_eq!(turn16(turn16(r, 1, 0), 1, 0), r);
        }
        // Une marche vers +x tournee d'un quart regarde vers +z ; une porte en miroir change de charniere ; un tronc
        // couche selon x passe selon z.
        let stairs = crate::woods::id(crate::woods::STAIRS, crate::woods::HINOKI);
        assert_eq!(turn_meta(stairs, 0 | 4, 0, 1), 2 | 4);
        let door = (crate::woods::START..crate::woods::END).find(|b| blocks::shape(*b) == blocks::Shape::Door).unwrap();
        assert_eq!(turn_meta(door, 0, 2, 0), 1 << blocks::DOOR_FACING | blocks::DOOR_HINGE);
        // Un rail qui monte vers +x monte vers +z, puis vers -x ; un virage garde ses deux bouts ; quatre quarts, le meme.
        use crate::signal::{rail_rise, RAIL_UP};
        assert_eq!(rail_rise(turn_couture(blocks::RAIL, RAIL_UP, 1)), Some([0, 0, 1]));
        assert_eq!(rail_rise(turn_couture(blocks::POWERED_RAIL, RAIL_UP | 8, 2)), Some([-1, 0, 0]));
        assert_eq!(turn_couture(blocks::RAIL, 2, 1), 4);
        for m in [0, 1, 2, 3, 4, 5, 16, 17, 48, 49] {
            assert_eq!((0..4).fold(m, |m, _| turn_couture(blocks::RAIL, m, 1)), m, "rail {m}");
        }
        let log = (crate::woods::START..crate::woods::END).find(|b| crate::woods::is_pillar(*b)).unwrap();
        assert_eq!((turn_meta(log, crate::woods::AXIS_X, 0, 1), turn_meta(log, 0, 0, 1)), (crate::woods::AXIS_Z, 0));
        assert_eq!(turn_meta(blocks::PISTON, 4, 0, 1), 1);
        assert_eq!(turn_meta(blocks::LEVER, 1 << 1, 0, 1), 3 << 1);
        assert!(kept(1.0, 0.99) && kept(0.5, 0.2) && !kept(0.5, 0.7));
    }
}
