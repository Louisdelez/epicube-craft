//! Police de l'interface, dessinee point par point pour le jeu.
//!
//! Les lettres font cinq points de large au plus et sept de haut, plus une rangee pour les jambages
//! (g, p, q, y) ; les accents des capitales depassent de deux rangees vers le haut. Un point de police
//! vaut une unite d'interface : la police est donc nette a toutes les echelles, sans arrondi ni lissage.
//!
//! Chaque dessin est une liste de rangees, de haut en bas ; '#' est un point plein.

/// Hauteur d'une ligne, en points : sept pour les lettres, un pour les jambages.
pub const HEIGHT: usize = 8;

/// Dessin d'un caractere : ses rangees, et la rangee de la ligne ou commence la premiere (0 = haut des capitales).
pub struct Shape {
    pub rows: Vec<String>,
    pub top: i32,
}

fn own(rows: &[&str]) -> Vec<String> {
    rows.iter().map(|r| r.to_string()).collect()
}

/// Lettres, chiffres et signes sans accent.
fn base(ch: char) -> Option<&'static [&'static str]> {
    Some(match ch {
        'A' => &[".###.", "#...#", "#...#", "#####", "#...#", "#...#", "#...#"],
        'B' => &["####.", "#...#", "#...#", "####.", "#...#", "#...#", "####."],
        'C' => &[".###.", "#...#", "#....", "#....", "#....", "#...#", ".###."],
        'D' => &["####.", "#...#", "#...#", "#...#", "#...#", "#...#", "####."],
        'E' => &["#####", "#....", "#....", "####.", "#....", "#....", "#####"],
        'F' => &["#####", "#....", "#....", "####.", "#....", "#....", "#...."],
        'G' => &[".###.", "#...#", "#....", "#.###", "#...#", "#...#", ".###."],
        'H' => &["#...#", "#...#", "#...#", "#####", "#...#", "#...#", "#...#"],
        'I' => &["###", ".#.", ".#.", ".#.", ".#.", ".#.", "###"],
        'J' => &["....#", "....#", "....#", "....#", "....#", "#...#", ".###."],
        'K' => &["#...#", "#..#.", "#.#..", "##...", "#.#..", "#..#.", "#...#"],
        'L' => &["#....", "#....", "#....", "#....", "#....", "#....", "#####"],
        'M' => &["#...#", "##.##", "#.#.#", "#.#.#", "#...#", "#...#", "#...#"],
        'N' => &["#...#", "##..#", "#.#.#", "#..##", "#...#", "#...#", "#...#"],
        'O' => &[".###.", "#...#", "#...#", "#...#", "#...#", "#...#", ".###."],
        'P' => &["####.", "#...#", "#...#", "####.", "#....", "#....", "#...."],
        'Q' => &[".###.", "#...#", "#...#", "#...#", "#.#.#", "#..#.", ".##.#"],
        'R' => &["####.", "#...#", "#...#", "####.", "#.#..", "#..#.", "#...#"],
        'S' => &[".####", "#....", "#....", ".###.", "....#", "....#", "####."],
        'T' => &["#####", "..#..", "..#..", "..#..", "..#..", "..#..", "..#.."],
        'U' => &["#...#", "#...#", "#...#", "#...#", "#...#", "#...#", ".###."],
        'V' => &["#...#", "#...#", "#...#", "#...#", "#...#", ".#.#.", "..#.."],
        'W' => &["#...#", "#...#", "#...#", "#.#.#", "#.#.#", "##.##", "#...#"],
        'X' => &["#...#", "#...#", ".#.#.", "..#..", ".#.#.", "#...#", "#...#"],
        'Y' => &["#...#", "#...#", ".#.#.", "..#..", "..#..", "..#..", "..#.."],
        'Z' => &["#####", "....#", "...#.", "..#..", ".#...", "#....", "#####"],
        'a' => &["", "", ".###.", "....#", ".####", "#...#", ".####"],
        'b' => &["#....", "#....", "####.", "#...#", "#...#", "#...#", "####."],
        'c' => &["", "", ".###.", "#...#", "#....", "#...#", ".###."],
        'd' => &["....#", "....#", ".####", "#...#", "#...#", "#...#", ".####"],
        'e' => &["", "", ".###.", "#...#", "#####", "#....", ".####"],
        'f' => &["..##", ".#..", "####", ".#..", ".#..", ".#..", ".#.."],
        'g' => &["", "", ".####", "#...#", "#...#", ".####", "....#", ".###."],
        'h' => &["#....", "#....", "####.", "#...#", "#...#", "#...#", "#...#"],
        'i' => &["#", "", "#", "#", "#", "#", "#"],
        'j' => &["..#", "", "..#", "..#", "..#", "..#", "..#", "##."],
        'k' => &["#...", "#...", "#..#", "#.#.", "##..", "#.#.", "#..#"],
        'l' => &["#.", "#.", "#.", "#.", "#.", "#.", ".#"],
        'm' => &["", "", "##.#.", "#.#.#", "#.#.#", "#...#", "#...#"],
        'n' => &["", "", "####.", "#...#", "#...#", "#...#", "#...#"],
        'o' => &["", "", ".###.", "#...#", "#...#", "#...#", ".###."],
        'p' => &["", "", "####.", "#...#", "#...#", "####.", "#....", "#...."],
        'q' => &["", "", ".####", "#...#", "#...#", ".####", "....#", "....#"],
        'r' => &["", "", "#.##", "##..", "#...", "#...", "#..."],
        's' => &["", "", ".####", "#....", ".###.", "....#", "####."],
        't' => &[".#..", ".#..", "###.", ".#..", ".#..", ".#..", "..##"],
        'u' => &["", "", "#...#", "#...#", "#...#", "#...#", ".####"],
        'v' => &["", "", "#...#", "#...#", "#...#", ".#.#.", "..#.."],
        'w' => &["", "", "#...#", "#...#", "#.#.#", "#.#.#", ".#.#."],
        'x' => &["", "", "#...#", ".#.#.", "..#..", ".#.#.", "#...#"],
        'y' => &["", "", "#...#", "#...#", "#...#", ".####", "....#", ".###."],
        'z' => &["", "", "#####", "...#.", "..#..", ".#...", "#####"],
        '0' => &[".###.", "#...#", "#..##", "#.#.#", "##..#", "#...#", ".###."],
        '1' => &["..#..", ".##..", "..#..", "..#..", "..#..", "..#..", ".###."],
        '2' => &[".###.", "#...#", "....#", "...#.", "..#..", ".#...", "#####"],
        '3' => &[".###.", "#...#", "....#", "..##.", "....#", "#...#", ".###."],
        '4' => &["...#.", "..##.", ".#.#.", "#..#.", "#####", "...#.", "...#."],
        '5' => &["#####", "#....", "####.", "....#", "....#", "#...#", ".###."],
        '6' => &["..##.", ".#...", "#....", "####.", "#...#", "#...#", ".###."],
        '7' => &["#####", "....#", "...#.", "..#..", ".#...", ".#...", ".#..."],
        '8' => &[".###.", "#...#", "#...#", ".###.", "#...#", "#...#", ".###."],
        '9' => &[".###.", "#...#", "#...#", ".####", "....#", "...#.", ".##.."],
        ' ' => &["...", "", "", "", "", "", ""],
        '!' => &["#", "#", "#", "#", "#", "", "#"],
        '"' => &["#.#", "#.#", "", "", "", "", ""],
        '#' => &[".#.#.", ".#.#.", "#####", ".#.#.", "#####", ".#.#.", ".#.#."],
        '$' => &["..#..", ".####", "#.#..", ".###.", "..#.#", "####.", "..#.."],
        '%' => &["##..#", "##..#", "...#.", "..#..", ".#...", "#..##", "#..##"],
        '&' => &[".##..", "#..#.", "#.#..", ".#...", "#.#.#", "#..#.", ".##.#"],
        '\'' => &["#", "#", "", "", "", "", ""],
        '(' => &[".#", "#.", "#.", "#.", "#.", "#.", ".#"],
        ')' => &["#.", ".#", ".#", ".#", ".#", ".#", "#."],
        '*' => &["", "#.#", ".#.", "#.#", "", "", ""],
        '+' => &["", "..#..", "..#..", "#####", "..#..", "..#..", ""],
        ',' => &["..", "", "", "", "", "", ".#", "#."],
        '-' => &["....", "", "", "####", "", "", ""],
        '.' => &["", "", "", "", "", "", "#"],
        '/' => &["....#", "...#.", "...#.", "..#..", ".#...", ".#...", "#...."],
        ':' => &["", "", "#", "", "", "#", ""],
        ';' => &["..", "", ".#", "", "", ".#", ".#", "#."],
        '<' => &["...#", "..#.", ".#..", "#...", ".#..", "..#.", "...#"],
        '=' => &["....", "", "####", "", "####", "", ""],
        '>' => &["#...", ".#..", "..#.", "...#", "..#.", ".#..", "#..."],
        '?' => &[".###.", "#...#", "....#", "...#.", "..#..", "", "..#.."],
        '@' => &[".###.", "#...#", "#.###", "#.#.#", "#.###", "#....", ".####"],
        '[' => &["##", "#.", "#.", "#.", "#.", "#.", "##"],
        '\\' => &["#....", ".#...", ".#...", "..#..", "...#.", "...#.", "....#"],
        ']' => &["##", ".#", ".#", ".#", ".#", ".#", "##"],
        '^' => &["..#..", ".#.#.", "#...#", "", "", "", ""],
        '_' => &[".....", "", "", "", "", "", "", "#####"],
        '`' => &["#.", ".#", "", "", "", "", ""],
        '{' => &["..#", ".#.", ".#.", "#..", ".#.", ".#.", "..#"],
        '|' => &["#", "#", "#", "#", "#", "#", "#", "#"],
        '}' => &["#..", ".#.", ".#.", "..#", ".#.", ".#.", "#.."],
        '~' => &[".....", "", ".#...", "#.#.#", "...#.", "", ""],
        '«' => &[".....", "", "..#.#", ".#.#.", "#.#..", ".#.#.", "..#.#"],
        '»' => &[".....", "", "#.#..", ".#.#.", "..#.#", ".#.#.", "#.#.."],
        '©' => &[".####.", "#....#", "#.##.#", "#.#..#", "#.##.#", "#....#", ".####."],
        '°' => &[".#.", "#.#", ".#.", "", "", "", ""],
        'µ' | 'μ' => &["", "", "#..#", "#..#", "#..#", "#.##", "##.#", "#..."],
        'Ω' => &[".###.", "#...#", "#...#", "#...#", "#...#", ".#.#.", "##.##"],
        '×' => &["...", "", "", "#.#", ".#.", "#.#", ""],
        '—' => &["......", "", "", "######", "", "", ""],
        '♪' => &["..##.", "..#.#", "..#..", "..#..", ".##..", "###..", ".#..."],
        'œ' => &["", "", ".#.##.", "#.#..#", "#.####", "#.#...", ".#.###"],
        'Œ' => &[".#.####", "#.##...", "#..#...", "#..###.", "#..#...", "#.##...", ".#.####"],
        // Les formules : les indices et les exposants, trois points de large.
        '₀' => &["...", "", "", "###", "#.#", "#.#", "#.#", "###"],
        '₁' => &["...", "", "", ".#.", "##.", ".#.", ".#.", "###"],
        '₂' => &["...", "", "", "##.", "..#", ".#.", "#..", "###"],
        '₃' => &["...", "", "", "###", "..#", ".##", "..#", "###"],
        '₄' => &["...", "", "", "#.#", "#.#", "###", "..#", "..#"],
        '₅' => &["...", "", "", "###", "#..", "##.", "..#", "##."],
        '₆' => &["...", "", "", ".##", "#..", "###", "#.#", "###"],
        '₇' => &["...", "", "", "###", "..#", ".#.", ".#.", ".#."],
        '₈' => &["...", "", "", "###", "#.#", ".#.", "#.#", "###"],
        '₉' => &["...", "", "", "###", "#.#", "###", "..#", "##."],
        '₊' => &["...", "", "", "", ".#.", "###", ".#.", ""],
        '₋' => &["...", "", "", "", "", "###", "", ""],
        'ₓ' => &["...", "", "", "", "#.#", ".#.", "#.#", ""],
        '⁰' => &["###", "#.#", "#.#", "###", "", "", ""],
        '¹' => &["##.", ".#.", ".#.", "###", "", "", ""],
        '²' => &["##.", "..#", ".#.", "###", "", "", ""],
        '³' => &["###", ".##", "..#", "###", "", "", ""],
        '⁴' => &["#.#", "###", "..#", "..#", "", "", ""],
        '⁵' => &["###", "##.", "..#", "##.", "", "", ""],
        '⁶' => &[".##", "#..", "###", "###", "", "", ""],
        '⁷' => &["###", "..#", ".#.", ".#.", "", "", ""],
        '⁸' => &["###", "###", "#.#", "###", "", "", ""],
        '⁹' => &["###", "###", "..#", "##.", "", "", ""],
        '⁺' => &["...", ".#.", "###", ".#.", "", "", ""],
        '⁻' => &["...", "", "###", "", "", "", ""],
        '□' => &[".....", "#####", "#...#", "#...#", "#...#", "#####", ""],
        '·' => &["...", "", "", ".#.", "", "", ""],
        '♥' => &[".....", "", ".#.#.", "#####", "#####", ".###.", "..#.."],
        _ => return None,
    })
}

/// Signe place au-dessus d'une lettre : ses deux rangees.
fn mark(kind: char) -> [&'static str; 2] {
    match kind {
        '\'' => ["...#.", "..#.."],
        '`' => [".#...", "..#.."],
        '^' => ["..#..", ".#.#."],
        // Le trait des voyelles longues du japonais (kikyō, gunjō, ryūjin).
        '-' => [".###.", "....."],
        _ => [".#.#.", "....."],
    }
}

/// (lettre de base, signe) d'un caractere accentue ; ',' est la cedille.
fn accented(ch: char) -> Option<(char, char)> {
    Some(match ch {
        'é' => ('e', '\''),
        'è' => ('e', '`'),
        'ê' => ('e', '^'),
        'ë' => ('e', ':'),
        'à' => ('a', '`'),
        'â' => ('a', '^'),
        'ä' => ('a', ':'),
        'î' => ('i', '^'),
        'ï' => ('i', ':'),
        'ô' => ('o', '^'),
        'ö' => ('o', ':'),
        'ù' => ('u', '`'),
        'û' => ('u', '^'),
        'ü' => ('u', ':'),
        'ç' => ('c', ','),
        'É' => ('E', '\''),
        'È' => ('E', '`'),
        'Ê' => ('E', '^'),
        'À' => ('A', '`'),
        'Â' => ('A', '^'),
        'Î' => ('I', '^'),
        'Ô' => ('O', '^'),
        'Ù' => ('U', '`'),
        'Û' => ('U', '^'),
        'Ç' => ('C', ','),
        'ā' => ('a', '-'),
        'ē' => ('e', '-'),
        'ī' => ('i', '-'),
        'ō' => ('o', '-'),
        'ū' => ('u', '-'),
        'Ā' => ('A', '-'),
        'Ē' => ('E', '-'),
        'Ī' => ('I', '-'),
        'Ō' => ('O', '-'),
        'Ū' => ('U', '-'),
        _ => return None,
    })
}

/// Dessin d'un caractere, ou None s'il n'est pas dans la police.
pub fn shape(ch: char) -> Option<Shape> {
    if let Some(rows) = base(ch) {
        return Some(Shape { rows: own(rows), top: 0 });
    }
    let Some((letter, kind)) = accented(ch) else {
        // G75 : le reste vient de la police japonaise.
        return ja_index(ch).map(ja_shape);
    };
    let mut rows = own(base(letter)?);
    if kind == ',' {
        // Cedille : un point sous la lettre, dans la rangee des jambages.
        rows.resize(HEIGHT, String::new());
        rows[HEIGHT - 1] = "..#..".to_string();
        return Some(Shape { rows, top: 0 });
    }
    let [a, b] = mark(kind);
    if letter == 'i' {
        // Le i perd son point : le signe, sur trois points de large, prend sa place.
        let (a, b) = match kind {
            '^' => (".#.", "#.#"),
            '-' => ("###", "..."),
            _ => ("#.#", "..."),
        };
        let mut out = vec![a.to_string(), b.to_string()];
        out.extend((0..5).map(|_| ".#.".to_string()));
        return Some(Shape { rows: out, top: 0 });
    }
    if letter.is_lowercase() {
        // Les deux rangees du haut d'une minuscule sont libres.
        rows[0] = a.to_string();
        rows[1] = b.to_string();
        return Some(Shape { rows, top: 0 });
    }
    // Capitale : le signe depasse au-dessus de la ligne. Sur le I, etroit, il se resserre.
    let (a, b) = match (letter, kind) {
        ('I', '-') => ("###", "..."),
        ('I', _) => (".#.", "#.#"),
        _ => (a, b),
    };
    let mut out = vec![a.to_string(), b.to_string()];
    out.extend(rows);
    Some(Shape { rows: out, top: -2 })
}

/// G75 : la police japonaise, Misaki Gothic (美咲ゴシック, police libre de Num Kadoma, voir `police/LISEZMOI.md`) :
/// les kana, les kanji des niveaux 1 et 2 de JIS et les signes au-delà de l'ASCII, sur la même grille de huit
/// rangées que les lettres du jeu. Onze octets par caractère, triés par code : le code (u16), l'avance, les 8 rangées.
static MISAKI: &[u8] = include_bytes!("police/misaki_gothic.bin");
const MISAKI_REC: usize = 11;

/// Nombre de caractères de la police japonaise.
pub fn ja_count() -> usize {
    MISAKI.len() / MISAKI_REC
}

fn ja_code(i: usize) -> u32 {
    u16::from_le_bytes([MISAKI[i * MISAKI_REC], MISAKI[i * MISAKI_REC + 1]]) as u32
}

/// Rang d'un caractère dans la police japonaise.
pub fn ja_index(ch: char) -> Option<usize> {
    let code = ch as u32;
    let (mut lo, mut hi) = (0, ja_count());
    while lo < hi {
        let mid = (lo + hi) / 2;
        match ja_code(mid).cmp(&code) {
            std::cmp::Ordering::Less => lo = mid + 1,
            std::cmp::Ordering::Greater => hi = mid,
            std::cmp::Ordering::Equal => return Some(mid),
        }
    }
    None
}

/// Dessin du caractère de rang `i` de la police japonaise : sept points de large en pleine chasse, trois en
/// demi-chasse ; l'espace d'un point entre deux caractères vient de l'avance (largeur + 1).
pub fn ja_shape(i: usize) -> Shape {
    let rec = &MISAKI[i * MISAKI_REC..(i + 1) * MISAKI_REC];
    let w = (rec[2] as usize).saturating_sub(1).max(1);
    let rows = rec[3..].iter().map(|bits| (0..w).map(|x| if bits & (0x80 >> x) != 0 { '#' } else { '.' }).collect()).collect();
    Shape { rows, top: 0 }
}

/// Hors du Latin-1, ce qui a son dessin : les voyelles longues du japonais (un trait au-dessus), puis le « œ » (cœur, bœuf), et les indices et exposants des formules.
pub const LONG: [char; 34] = [
    'ā', 'ē', 'ī', 'ō', 'ū', 'Ā', 'Ē', 'Ī', 'Ō', 'Ū', 'œ', 'Œ', '₀', '₁', '₂', '₃', '₄', '₅', '₆', '₇', '₈', '₉', '₊', '₋', 'ₓ', '⁰', '⁴', '⁵', '⁶', '⁷', '⁸', '⁹', '⁺', '⁻',
];

/// Largeur d'un dessin, en points.
pub fn width(shape: &Shape) -> usize {
    shape.rows.iter().map(|r| r.len()).max().unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_character_the_game_writes_has_a_shape() {
        // Tout l'ASCII affichable, et les lettres accentuees du francais.
        for ch in (32u8..127).map(|b| b as char).chain("éèêëàâäîïôöùûüçÉÈÊÀÂÎÔÙÛÇ«»°×µΩ".chars()) {
            let s = shape(ch).unwrap_or_else(|| panic!("pas de dessin pour {ch:?}"));
            let w = width(&s);
            assert!((1..=5).contains(&w), "{ch:?} : largeur {w}");
            assert!(s.rows.len() <= HEIGHT + 2 && s.top >= -2, "{ch:?} : trop haut");
            assert!(s.rows.iter().all(|r| r.chars().all(|c| c == '#' || c == '.')), "{ch:?} : caractere parasite");
            // Rien sous la rangee des jambages.
            assert!(s.top + s.rows.len() as i32 <= HEIGHT as i32, "{ch:?} deborde sous la ligne");
            if ch != ' ' {
                assert!(s.rows.iter().any(|r| r.contains('#')), "{ch:?} est vide");
            }
        }
        // Les lettres se distinguent les unes des autres.
        let mut seen = std::collections::HashMap::new();
        for ch in (33u8..127).map(|b| b as char) {
            let s = shape(ch).unwrap();
            let key = format!("{}|{:?}", s.top, s.rows.iter().map(|r| format!("{r:.<5}")).collect::<Vec<_>>());
            if let Some(other) = seen.insert(key, ch) {
                panic!("{ch:?} et {other:?} ont le meme dessin");
            }
        }
    }

    #[test]
    fn accents_sit_above_their_letter() {
        // Minuscule : le signe occupe les deux rangees libres, la lettre ne bouge pas.
        let (e, plain) = (shape('é').unwrap(), shape('e').unwrap());
        assert_eq!(e.top, 0);
        assert_eq!(e.rows[2..], plain.rows[2..]);
        assert!(e.rows[0].contains('#'));
        // Capitale : la lettre reste entiere, le signe depasse de deux rangees.
        let (cap, plain) = (shape('É').unwrap(), shape('E').unwrap());
        assert_eq!(cap.top, -2);
        assert_eq!(cap.rows[2..], plain.rows[..]);
        // Cedille dans la rangee des jambages ; i sans son point.
        assert_eq!(shape('ç').unwrap().rows[7], "..#..");
        assert_eq!(width(&shape('î').unwrap()), 3);
        // Les voyelles longues du japonais : un trait au-dessus de la lettre, qui ne bouge pas.
        for (long, plain) in LONG.iter().zip(['a', 'e', 'i', 'o', 'u', 'A', 'E', 'I', 'O', 'U']) {
            let (l, p) = (shape(*long).unwrap(), shape(plain).unwrap());
            // Le i, etroit, est redessine sur trois points de large ; les autres lettres gardent leur dessin.
            if plain != 'i' {
                assert_eq!(&l.rows[2..], if plain.is_lowercase() { &p.rows[2..] } else { &p.rows[..] }, "{long}");
            }
            assert!(l.rows[0].chars().all(|c| c == '#' || c == '.') && l.rows[0].contains("###") && !l.rows[1].contains('#'), "{long}");
        }
        assert!(shape('🙂').is_none());
    }

    #[test]
    fn japanese_has_its_shapes() {
        // Kana, kanji, ponctuation et formes pleine chasse : sept points sur la grille des capitales.
        assert!(ja_count() > 7000);
        for ch in "あいうえおアイウエオ日本語設定木石火水一二三。、「」！？：（）ー・".chars() {
            let s = shape(ch).unwrap_or_else(|| panic!("pas de dessin pour {ch:?}"));
            assert_eq!(width(&s), 7, "{ch:?}");
            assert_eq!(s.rows.len(), HEIGHT, "{ch:?}");
            assert!(s.rows.iter().any(|r| r.contains('#')), "{ch:?} est vide");
            // Rien dans la rangee des jambages : les caracteres tiennent dans les sept rangees des capitales.
            assert!(!s.rows[7].contains('#'), "{ch:?}");
        }
        // Le dessin d'un caractere est bien le sien : 日 est un cadre ferme coupe en deux.
        let hi = shape('日').unwrap();
        assert!(hi.rows[0].contains("######") && hi.rows[3].contains("######") && hi.rows[6].contains("######"));
        // Les codes sont tries : la recherche les retrouve tous.
        for i in 0..ja_count() {
            assert_eq!(ja_index(char::from_u32(ja_code(i)).unwrap()), Some(i));
        }
        // L'ASCII et les lettres accentuees gardent la police du jeu ; la police japonaise a aussi l'ASCII, en
        // demi-chasse, pour l'option « Police Unicode forcée ».
        assert_eq!(shape('A').unwrap().rows[0], ".###.");
        assert_eq!(width(&ja_shape(ja_index('A').unwrap())), 3);
        assert_eq!(shape('é').unwrap().rows.len(), 7);
    }
}
