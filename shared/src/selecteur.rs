//! G12 : la lecture des commandes a la Minecraft 26.3 (StringReader, EntitySelectorParser, EntitySelectorOptions,
//! MinMaxBounds, TimeArgument) :
//! - le decoupage d'une ligne en mots qui garde ensemble ce qui est entre crochets, accolades ou guillemets
//!   (`@e[type=oni, distance=..5]` est un seul mot) ;
//! - les selecteurs `@p @a @r @s @e @n` et leurs arguments : `type`, `name`, `distance`, `x y z`, `dx dy dz`,
//!   `limit`, `sort`, `tag`, `team`, `gamemode`, `level`, `scores`, `x_rotation`, `y_rotation` (chacun aussi en
//!   francais : `genre`, `nom`, `limite`, `tri`, `etiquette`, `equipe`, `mode`, `niveau`) ;
//! - les bornes `3`, `..5`, `1..`, `1..5` ;
//! - les durees `20` (ticks), `20t`, `5s`, `2d` (jours de 24 000 ticks).
use crate::commands::{mob_from, plain};

/// Decoupe une ligne en mots : les espaces separent, sauf entre crochets, accolades ou guillemets.
pub fn tokens(line: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let (mut depth, mut quote) = (0i32, false);
    for ch in line.chars() {
        match ch {
            '"' => {
                quote = !quote;
                cur.push(ch);
            }
            '[' | '{' if !quote => {
                depth += 1;
                cur.push(ch);
            }
            ']' | '}' if !quote => {
                depth -= 1;
                cur.push(ch);
            }
            c if c.is_whitespace() && !quote && depth <= 0 => {
                if !cur.is_empty() {
                    out.push(std::mem::take(&mut cur));
                }
            }
            c => cur.push(c),
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

/// Separe sur les virgules qui ne sont ni entre crochets, ni entre accolades, ni entre guillemets.
pub fn split_top(text: &str, sep: char) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let (mut depth, mut quote) = (0i32, false);
    for ch in text.chars() {
        match ch {
            '"' => {
                quote = !quote;
                cur.push(ch);
            }
            '[' | '{' if !quote => {
                depth += 1;
                cur.push(ch);
            }
            ']' | '}' if !quote => {
                depth -= 1;
                cur.push(ch);
            }
            c if c == sep && !quote && depth == 0 => out.push(std::mem::take(&mut cur)),
            c => cur.push(c),
        }
    }
    if !cur.trim().is_empty() || !out.is_empty() {
        out.push(cur);
    }
    out.into_iter().map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect()
}

/// Retire les guillemets autour d'un texte.
pub fn unquote(text: &str) -> String {
    let t = text.trim();
    if t.len() >= 2 && t.starts_with('"') && t.ends_with('"') {
        t[1..t.len() - 1].replace("\\\"", "\"")
    } else {
        t.to_string()
    }
}

/// Retire l'espace de noms (`minecraft:`, `epicube:`).
pub fn bare(word: &str) -> &str {
    word.rsplit_once(':').map_or(word, |(_, w)| w)
}

/// Une borne, ouverte d'un cote ou des deux (MinMaxBounds).
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Range {
    pub min: Option<f64>,
    pub max: Option<f64>,
}

impl Range {
    pub fn parse(text: &str) -> Result<Range, String> {
        let bad = || format!("Borne invalide : {text} (3, ..5, 1.., 1..5)");
        let num = |s: &str| -> Result<Option<f64>, String> { if s.is_empty() { Ok(None) } else { s.parse::<f64>().map(Some).map_err(|_| bad()) } };
        let r = match text.split_once("..") {
            Some((a, b)) => Range { min: num(a)?, max: num(b)? },
            None => {
                let v = num(text)?.ok_or_else(bad)?;
                Range { min: Some(v), max: Some(v) }
            }
        };
        if r.min.is_none() && r.max.is_none() {
            return Err(bad());
        }
        if let (Some(a), Some(b)) = (r.min, r.max) {
            if a > b {
                return Err(format!("Borne a l'envers : {text}"));
            }
        }
        Ok(r)
    }

    pub fn contains(&self, v: f64) -> bool {
        self.min.is_none_or(|m| v >= m) && self.max.is_none_or(|m| v <= m)
    }
}

/// Le genre d'entite d'un argument `type`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Player,
    Mob(crate::mobs::Espece),
    /// Un objet pose au sol.
    Item,
}

/// Lit un genre d'entite : `joueur`, `objet`, ou une creature de `/invoquer` (avec ou sans espace de noms).
pub fn kind_from(word: &str) -> Option<Kind> {
    let w = plain(bare(word));
    match w.as_str() {
        "joueur" | "player" => Some(Kind::Player),
        "objet" | "item" => Some(Kind::Item),
        _ => mob_from(&w).map(Kind::Mob),
    }
}

/// L'ordre d'un selecteur.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sort {
    Nearest,
    Furthest,
    Random,
    Arbitrary,
}

/// Les arguments d'un selecteur.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Opts {
    /// (exclu ?, genre)
    pub kinds: Vec<(bool, Kind)>,
    pub names: Vec<(bool, String)>,
    pub distance: Option<Range>,
    pub at: [Option<f64>; 3],
    pub delta: [Option<f64>; 3],
    pub limit: Option<usize>,
    pub sort: Option<Sort>,
    /// (exclu ?, etiquette) ; une etiquette vide : « sans etiquette » (ou « avec », exclue).
    pub tags: Vec<(bool, String)>,
    pub teams: Vec<(bool, String)>,
    pub modes: Vec<(bool, u8)>,
    pub level: Option<Range>,
    pub scores: Vec<(String, Range)>,
    pub x_rot: Option<Range>,
    pub y_rot: Option<Range>,
}

impl Opts {
    /// Un argument qui borne le lieu : il restreint au monde de qui execute.
    pub fn places(&self) -> bool {
        self.distance.is_some() || self.at.iter().any(|v| v.is_some()) || self.delta.iter().any(|v| v.is_some())
    }
}

/// Un selecteur : sa lettre et ses arguments.
#[derive(Clone, Debug, PartialEq)]
pub struct Selector {
    pub base: char,
    pub opts: Opts,
}

impl Selector {
    /// Le selecteur ne vise que des joueurs (`@p @a @r`, ou `type=joueur`).
    pub fn players_only(&self) -> bool {
        matches!(self.base, 'p' | 'a' | 'r') || self.opts.kinds.iter().any(|k| !k.0 && k.1 == Kind::Player)
    }
    /// Combien en garder au plus.
    pub fn limit(&self) -> Option<usize> {
        self.opts.limit.or(matches!(self.base, 'p' | 'r' | 'n' | 's').then_some(1))
    }
    pub fn sort(&self) -> Sort {
        self.opts.sort.unwrap_or(match self.base {
            'p' | 'n' => Sort::Nearest,
            'r' => Sort::Random,
            _ => Sort::Arbitrary,
        })
    }
}

/// Lit un selecteur ; None si le mot n'en est pas un (un nom de joueur).
pub fn parse(word: &str) -> Result<Option<Selector>, String> {
    let Some(rest) = word.strip_prefix('@') else { return Ok(None) };
    let mut chars = rest.chars();
    let base = chars.next().ok_or("Selecteur incomplet")?;
    if !matches!(base, 'p' | 'a' | 'r' | 's' | 'e' | 'n') {
        return Err(format!("Selecteur inconnu : @{base} (@p, @a, @r, @s, @e, @n)"));
    }
    let tail: String = chars.collect();
    let mut opts = Opts::default();
    if !tail.is_empty() {
        let inner = tail.strip_prefix('[').and_then(|t| t.strip_suffix(']')).ok_or_else(|| format!("Arguments mal fermes : {word}"))?;
        for part in split_top(inner, ',') {
            let (k, v) = part.split_once('=').ok_or_else(|| format!("Argument sans valeur : {part}"))?;
            let (k, v) = (plain(k.trim()), v.trim());
            let (neg, val) = match v.strip_prefix('!') {
                Some(x) => (true, x.trim()),
                None => (false, v),
            };
            let num = |s: &str| s.parse::<f64>().map_err(|_| format!("Nombre invalide : {s}"));
            match k.as_str() {
                "type" | "genre" => opts.kinds.push((neg, kind_from(val).ok_or_else(|| format!("Genre inconnu : {val}"))?)),
                "name" | "nom" => opts.names.push((neg, unquote(val))),
                "distance" => {
                    let r = Range::parse(val)?;
                    if r.min.is_some_and(|m| m < 0.0) {
                        return Err("Une distance ne peut etre negative".into());
                    }
                    opts.distance = Some(r);
                }
                "x" => opts.at[0] = Some(num(val)?),
                "y" => opts.at[1] = Some(num(val)?),
                "z" => opts.at[2] = Some(num(val)?),
                "dx" => opts.delta[0] = Some(num(val)?),
                "dy" => opts.delta[1] = Some(num(val)?),
                "dz" => opts.delta[2] = Some(num(val)?),
                "limit" | "limite" => {
                    let n: usize = val.parse().map_err(|_| format!("Limite invalide : {val}"))?;
                    if n == 0 {
                        return Err("La limite doit valoir au moins 1".into());
                    }
                    opts.limit = Some(n);
                }
                "sort" | "tri" => {
                    opts.sort = Some(match plain(val).as_str() {
                        "nearest" | "proche" => Sort::Nearest,
                        "furthest" | "loin" => Sort::Furthest,
                        "random" | "hasard" => Sort::Random,
                        "arbitrary" | "quelconque" => Sort::Arbitrary,
                        _ => return Err(format!("Tri inconnu : {val} (proche, loin, hasard, quelconque)")),
                    })
                }
                "tag" | "etiquette" => opts.tags.push((neg, val.to_string())),
                "team" | "equipe" => opts.teams.push((neg, val.to_string())),
                "gamemode" | "mode" => {
                    let m = crate::commands::index_of(&crate::commands::MODES, val)
                        .or_else(|| ["survival", "creative", "adventure", "spectator"].iter().position(|e| *e == plain(val)).map(|i| i as u8))
                        .ok_or_else(|| format!("Mode inconnu : {val}"))?;
                    opts.modes.push((neg, m));
                }
                "level" | "niveau" => opts.level = Some(Range::parse(val)?),
                "x_rotation" => opts.x_rot = Some(Range::parse(val)?),
                "y_rotation" => opts.y_rot = Some(Range::parse(val)?),
                "scores" => {
                    let inner = val.strip_prefix('{').and_then(|t| t.strip_suffix('}')).ok_or("scores={objectif=borne,...}")?;
                    for s in split_top(inner, ',') {
                        let (o, r) = s.split_once('=').ok_or_else(|| format!("Score mal ecrit : {s}"))?;
                        opts.scores.push((o.trim().to_string(), Range::parse(r.trim())?));
                    }
                }
                _ => return Err(format!("Argument inconnu : {k}")),
            }
        }
    }
    if base == 's' && opts.limit.is_some() {
        return Err("@s ne prend pas de limite".into());
    }
    Ok(Some(Selector { base, opts }))
}

/// Une duree : `20` (ticks), `20t`, `5s` (secondes), `2d` (jours de 24 000 ticks) (TimeArgument).
pub fn ticks(word: &str) -> Option<i64> {
    let w = word.trim();
    let (num, mul) = match w.chars().last()? {
        't' => (&w[..w.len() - 1], 1.0),
        's' => (&w[..w.len() - 1], 20.0),
        'd' => (&w[..w.len() - 1], 24000.0),
        _ => (w, 1.0),
    };
    let v = num.parse::<f64>().ok().filter(|v| v.is_finite() && *v >= 0.0)?;
    Some((v * mul).round() as i64)
}

/// Normalise un angle en degres dans [-180, 180).
pub fn wrap_deg(a: f64) -> f64 {
    (a + 180.0).rem_euclid(360.0) - 180.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_selectors_bounds_and_durations() {
        assert_eq!(tokens("tuer @e[type=oni, distance=..5] ok"), vec!["tuer", "@e[type=oni, distance=..5]", "ok"]);
        assert_eq!(tokens("texte @a {\"text\":\"a b\"}"), vec!["texte", "@a", "{\"text\":\"a b\"}"]);
        assert_eq!(tokens("dire \"un deux\" trois"), vec!["dire", "\"un deux\"", "trois"]);
        let r = Range::parse("..5").unwrap();
        assert!(r.contains(5.0) && r.contains(-3.0) && !r.contains(5.1));
        assert!(Range::parse("1..3").unwrap().contains(2.0) && !Range::parse("3").unwrap().contains(2.0));
        assert!(Range::parse("5..1").is_err() && Range::parse("..").is_err());
        let s = parse("@e[type=!oni,distance=1..8,limit=3,sort=furthest,tag=a,tag=!b,scores={kills=2..}]").unwrap().unwrap();
        assert_eq!(s.base, 'e');
        assert_eq!(s.opts.kinds, vec![(true, Kind::Mob(crate::mobs::ZOMBIE))]);
        assert_eq!((s.limit(), s.sort()), (Some(3), Sort::Furthest));
        assert_eq!(s.opts.tags, vec![(false, "a".to_string()), (true, "b".to_string())]);
        assert_eq!(s.opts.scores, vec![("kills".to_string(), Range { min: Some(2.0), max: None })]);
        assert!(s.opts.places());
        let p = parse("@p").unwrap().unwrap();
        assert!(p.players_only() && p.limit() == Some(1) && p.sort() == Sort::Nearest);
        assert_eq!(parse("@n").unwrap().unwrap().sort(), Sort::Nearest);
        assert!(parse("Ren").unwrap().is_none());
        assert!(parse("@q").is_err() && parse("@e[limit=0]").is_err() && parse("@e[voler=1]").is_err() && parse("@s[limit=2]").is_err());
        assert_eq!(parse("@e[type=minecraft:player,gamemode=creative]").unwrap().unwrap().opts.modes, vec![(false, 1)]);
        assert_eq!((ticks("20"), ticks("5s"), ticks("2d"), ticks("7t"), ticks("x")), (Some(20), Some(100), Some(48000), Some(7), None));
        assert_eq!(wrap_deg(270.0), -90.0);
    }
}
