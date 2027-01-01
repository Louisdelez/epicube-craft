//! G12 : les commandes d'outils de Minecraft 26.3, en nos propres mots :
//! - `/sagasu` (locate) : la plus proche structure ou le plus proche pays, et sa distance ;
//! - `/batir arbre` (place feature) : faire pousser un arbre ici ;
//! - `/garder_charge` (forceload) : des chunks qui restent charges et vivants sans joueur ;
//! - `/rythme` (tick) : le rythme du serveur, le geler, avancer pas a pas, courir ;
//! - `/remplir_biome` (fillbiome) : changer le pays d'une zone, par cases de 4 x 4 colonnes ;
//! - `/disperser` (spreadplayers), `/monter` (ride), `/tourner` (rotate), `/blesser` (damage) ;
//! - `/posseder` (spectate), `/omikuji` (random), `/chrono` (stopwatch), `/calcul`, `/geste` (swing) ;
//! - `/dialogue` (dialog) et `/filtre` (les effets d'ecran).
use super::*;
use crate::ordres::{from_mc, look_at, Ent};
use shared::commands as cmd;
use shared::mobs as mk;
use std::collections::BTreeMap;

/// Le rythme du serveur (TickRateManager), qui ne se garde pas avec le monde.
#[derive(Default)]
pub struct Pace {
    /// Ticks par seconde voulus (0 : le rythme normal, `TPS`).
    pub rate: f64,
    pub frozen: bool,
    /// Ticks qu'il reste a faire, geles, un a un (`/rythme pas`).
    pub steps: u32,
    /// Ticks qu'il reste a faire au plus vite (`/rythme sprint`), et quand la course a commence.
    pub sprint: u64,
    pub sprint_from: Option<(std::time::Instant, u64)>,
}

impl Pace {
    pub fn tps(&self) -> f64 {
        if self.rate > 0.0 {
            self.rate
        } else {
            TPS as f64
        }
    }
}

/// Le nom d'une valeur d'enumeration en mots (`SunflowerPlains` -> `sunflower_plains`).
pub fn snake(debug: &str) -> String {
    let mut out = String::new();
    for (k, c) in debug.chars().enumerate() {
        if c.is_uppercase() && k > 0 {
            out.push('_');
        }
        out.extend(c.to_lowercase());
    }
    out
}

/// Un nom affiche en mot de commande (`Plaine de susuki` -> `plaine_de_susuki`).
fn word(name: &str) -> String {
    cmd::plain(name).replace([' ', '\'', '-'], "_")
}

/// Le pays de la surface que nomme un mot : son nom francais, ou celui de Minecraft.
pub fn pays_from(w: &str) -> Option<shared::pays::Pays> {
    let w = word(shared::selecteur::bare(w));
    shared::pays::toutes().find(|p| word(&p.name()) == w || p.fiche().map_or_else(|| snake(&format!("{p:?}")) == w, |c| c.mot == w))
}

/// Les structures de `/sagasu` : mot, monde.
pub const STRUCTURES: [(&str, shared::terre::Terre); 22] = [
    ("village", 0),
    ("sanctuaire", 0),
    ("kofun", 0),
    ("temple", 0),
    ("ruine", 0),
    ("cabane", 0),
    ("kamakura", 0),
    ("yagura", 0),
    ("camp", 0),
    ("yashiki", 0),
    ("jingu", 0),
    ("ryugu", 0),
    ("kurayami", 0),
    ("dojo", 0),
    ("epave", 0),
    ("wako", 0),
    ("minasoko", 0),
    ("shukuba", 0),
    ("kozan", 0),
    ("forteresse", 1),
    ("onigashima", 1),
    ("cite_celeste", 2),
];

fn kind_of(w: &str) -> Option<shared::structures::Kind> {
    use shared::structures::Kind::*;
    Some(match w {
        "village" => Village,
        "sanctuaire" => Shrine,
        "kofun" => Kofun,
        "temple" => Temple,
        "ruine" => Ruin,
        "cabane" => Hut,
        "kamakura" => Kamakura,
        "yagura" => Yagura,
        "camp" => Camp,
        "yashiki" => Yashiki,
        "jingu" => Jingu,
        "ryugu" => Ryugu,
        "kurayami" => Kurayami,
        "dojo" => Dojo,
        "epave" => Epave,
        "wako" => Wako,
        "minasoko" => Minasoko,
        "shukuba" => Shukuba,
        "kozan" => Kozan,
        _ => return None,
    })
}

/// Les genres de degats de `/blesser` : mot francais, mot de Minecraft.
const DAMAGE: [(&str, &str); 14] = [
    ("coup", "generic"),
    ("attaque", "mob_attack"),
    ("fleche", "arrow"),
    ("explosion", "explosion"),
    ("chute", "fall"),
    ("lave", "lava"),
    ("feu", "in_fire"),
    ("brulure", "on_fire"),
    ("noyade", "drown"),
    ("faim", "starve"),
    ("magie", "magic"),
    ("malediction", "wither"),
    ("vide", "out_of_world"),
    ("foudre", "lightning_bolt"),
];

fn dmg_of(k: usize) -> crate::blessure::Dmg {
    use crate::blessure::Dmg::*;
    [Attack, Attack, Projectile, Explosion, Fall, Lava, InFire, OnFire, Drown, Starve, Magic, Wither, Void, Lightning][k]
}

/// Un generateur de tirages (le Xoroshiro des RandomSequence, ici un splitmix de 64 bits).
fn next(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

fn now_ms() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64)
}

/// Une expression de `/calcul` : nombres, + - * / % ^, parentheses, fonctions (abs, min, max, racine, plancher,
/// plafond, arrondi) et scores (`$nom:objectif`).
struct Calc<'a> {
    s: &'a [u8],
    i: usize,
    score: &'a dyn Fn(&str, &str) -> Option<f64>,
}

impl Calc<'_> {
    fn ws(&mut self) {
        while self.s.get(self.i).is_some_and(|c| c.is_ascii_whitespace()) {
            self.i += 1;
        }
    }
    fn eat(&mut self, c: u8) -> bool {
        self.ws();
        if self.s.get(self.i) == Some(&c) {
            self.i += 1;
            true
        } else {
            false
        }
    }
    fn sum(&mut self) -> Result<f64, String> {
        let mut v = self.product()?;
        loop {
            if self.eat(b'+') {
                v += self.product()?;
            } else if self.eat(b'-') {
                v -= self.product()?;
            } else {
                return Ok(v);
            }
        }
    }
    fn product(&mut self) -> Result<f64, String> {
        let mut v = self.power()?;
        loop {
            if self.eat(b'*') {
                v *= self.power()?;
            } else if self.eat(b'/') {
                let d = self.power()?;
                if d == 0.0 {
                    return Err("Division par zéro".into());
                }
                v /= d;
            } else if self.eat(b'%') {
                let d = self.power()?;
                if d == 0.0 {
                    return Err("Division par zéro".into());
                }
                v = v.rem_euclid(d);
            } else {
                return Ok(v);
            }
        }
    }
    fn power(&mut self) -> Result<f64, String> {
        let b = self.unary()?;
        if self.eat(b'^') {
            return Ok(b.powf(self.power()?));
        }
        Ok(b)
    }
    fn unary(&mut self) -> Result<f64, String> {
        if self.eat(b'-') {
            return Ok(-self.unary()?);
        }
        self.atom()
    }
    fn atom(&mut self) -> Result<f64, String> {
        self.ws();
        if self.eat(b'(') {
            let v = self.sum()?;
            if !self.eat(b')') {
                return Err("« ) » attendu".into());
            }
            return Ok(v);
        }
        let start = self.i;
        if self.s.get(self.i) == Some(&b'$') {
            self.i += 1;
            while self.s.get(self.i).is_some_and(|c| c.is_ascii_alphanumeric() || b"_:#.-".contains(c)) {
                self.i += 1;
            }
            let w = String::from_utf8_lossy(&self.s[start + 1..self.i]).into_owned();
            let (name, obj) = w.split_once(':').ok_or("Un score s'écrit $nom:objectif")?;
            return (self.score)(name, obj).ok_or_else(|| format!("Pas de score {obj} pour {name}"));
        }
        while self.s.get(self.i).is_some_and(|c| c.is_ascii_alphanumeric() || *c == b'.' || *c == b'_') {
            self.i += 1;
        }
        let w = String::from_utf8_lossy(&self.s[start..self.i]).into_owned();
        if w.is_empty() {
            return Err("Nombre attendu".into());
        }
        if let Ok(n) = w.parse::<f64>() {
            return Ok(n);
        }
        let mut args = Vec::new();
        if self.eat(b'(') {
            if !self.eat(b')') {
                loop {
                    args.push(self.sum()?);
                    if self.eat(b',') || self.eat(b';') {
                        continue;
                    }
                    if self.eat(b')') {
                        break;
                    }
                    return Err("« , » ou « ) » attendu".into());
                }
            }
        }
        let one = |args: &[f64]| args.first().copied().ok_or(format!("{w}(x)"));
        Ok(match w.as_str() {
            "pi" => std::f64::consts::PI,
            "abs" => one(&args)?.abs(),
            "racine" | "sqrt" => one(&args)?.sqrt(),
            "plancher" | "floor" => one(&args)?.floor(),
            "plafond" | "ceil" => one(&args)?.ceil(),
            "arrondi" | "round" => one(&args)?.round(),
            "min" => args.iter().copied().reduce(f64::min).ok_or("min(a, b)")?,
            "max" => args.iter().copied().reduce(f64::max).ok_or("max(a, b)")?,
            _ => return Err(format!("Inconnu : {w}")),
        })
    }
}

/// Calcule une expression de `/calcul`.
pub fn calc(text: &str, score: &dyn Fn(&str, &str) -> Option<f64>) -> Result<f64, String> {
    let mut c = Calc { s: text.as_bytes(), i: 0, score };
    let v = c.sum()?;
    c.ws();
    if c.i != c.s.len() {
        return Err(format!("Texte en trop : {}", &text[c.i..]));
    }
    if !v.is_finite() {
        return Err("Résultat infini".into());
    }
    Ok(v)
}

impl Server {
    /// /sagasu structure <nom> | biome <pays> (LocateCommand : 100 chunks pour une structure, 6 400 blocs par pas
    /// de 32 pour un pays).
    pub(crate) fn cmd_locate(&mut self, id: u32, args: &[&str]) -> Result<String, String> {
        let usage = "/sagasu structure <nom> | biome <pays>";
        let src = self.source(id);
        let (x, z) = (src.pos[0].floor() as i32, src.pos[2].floor() as i32);
        let seed = self.world.graine();
        let what = cmd::plain(args.first().ok_or(usage)?);
        let w = cmd::plain(shared::selecteur::bare(args.get(1).ok_or(usage)?));
        let (name, at) = match what.as_str() {
            // Dans l'Astral, les lieux inventes aussi.
            "structure" if shared::planete::astral::SORTES.iter().any(|s| s.0 == w) && src.dim == shared::terre::ASTRAL => {
                let s = shared::planete::astral::SORTES.iter().find(|s| s.0 == w).ok_or(usage)?;
                let p = self.lieux_astraux.as_ref().and_then(|t| t.chercher(s.2, x, z));
                (s.1.to_string(), p.map(|p| (p[0], Some(p[1]), p[2])))
            }
            // La Terre : un vrai lieu, par sa sorte ou par son nom.
            "structure" if shared::terre::globe(src.dim) => {
                let (la, lo) = shared::planete::globe::latlon_de(src.pos[0], src.pos[2]);
                self.vrai_lieu(&args[1..].join(" "), la, lo)?
            }
            // Un pays qui a son propre sol a ses propres villages.
            "structure" if w == "village" && shared::terre::sol(src.dim).is_some() => {
                let trouve = shared::terre::sol(src.dim).and_then(|sol| (sol.village)(seed, x, z, 6400));
                ("Village".to_string(), trouve.map(|p| (p[0], Some(p[1]), p[2])))
            }
            // Les lieux d'un pays : ses villages, ses petits lieux, ses donjons, ses merveilles, ses grottes.
            "structure" if shared::terre::sol(src.dim).is_some() => {
                let sol = shared::terre::sol(src.dim).ok_or(usage)?;
                let Some((nom, p)) = (sol.chercher)(seed, &w, x, z) else {
                    let choix: Vec<String> = std::iter::once("village".to_string()).chain((sol.lieux)()).collect();
                    return Err(format!("Structure inconnue : {w}. Choix : {}", choix.join(", ")));
                };
                (nom.to_string(), p.map(|p| (p[0], Some(p[1]), p[2])))
            }
            "structure" => {
                let (_, dim) = STRUCTURES.iter().find(|s| s.0 == w).ok_or_else(|| format!("Structure inconnue : {w}. Choix : {}", STRUCTURES.map(|s| s.0).join(", ")))?;
                if *dim != src.dim {
                    return Err(format!("Pas de {w} dans ce monde"));
                }
                match w.as_str() {
                    "forteresse" | "onigashima" => {
                        let want = if w == "forteresse" { shared::toride::Complex::Fortress } else { shared::toride::Complex::Bastion };
                        let r = 16 * shared::toride::REGION;
                        let (rx, rz) = (x.div_euclid(r), z.div_euclid(r));
                        let found = (0..=8)
                            .flat_map(|k: i32| (-k..=k).flat_map(move |a| [(a, -k), (a, k), (-k, a), (k, a)]))
                            .filter_map(|(a, b)| shared::toride::complex(seed, rx + a, rz + b))
                            .filter(|(k, _)| *k == want)
                            .map(|(_, c)| [c[0] * 16 + 8, c[1] * 16 + 8])
                            .min_by_key(|p| ((p[0] - x) as i64).pow(2) + ((p[1] - z) as i64).pow(2));
                        (w.clone(), found.map(|p| (p[0], None, p[1])))
                    }
                    "cite_celeste" => {
                        let (rx, rz) = (x.div_euclid(320), z.div_euclid(320));
                        let found = (0..=10)
                            .flat_map(|k: i32| (-k..=k).flat_map(move |a| [(a, -k), (a, k), (-k, a), (k, a)]))
                            .find_map(|(a, b)| (0..20).flat_map(|i| (0..20).map(move |j| (i, j))).find_map(|(i, j)| shared::tenku::start(seed, (rx + a) * 20 + i, (rz + b) * 20 + j)));
                        (w.clone(), found.map(|p| (p[0], Some(p[1]), p[2])))
                    }
                    _ => {
                        let kind = kind_of(&w).unwrap();
                        let s = shared::structures::find(seed, kind, x, z, 1600);
                        (kind.name().to_string(), s.map(|s| (s.x, Some(s.y), s.z)))
                    }
                }
            }
            "biome" | "pays" => {
                let test: Box<dyn Fn(i32, i32) -> bool> = match src.dim {
                    d if d != shared::terre::YOMI && !shared::terre::vide(d) => {
                        let p = pays_from(&w).ok_or_else(|| format!("Pays inconnu : {w}"))?;
                        Box::new(move |a, b| shared::gen::pays_at(seed, a, b) == p)
                    }
                    shared::terre::YOMI => {
                        let w2 = w.clone();
                        Box::new(move |a, b| {
                            let y = shared::gen::yomi_biome(seed, a, b);
                            snake(&format!("{y:?}")) == w2 || word(y.name()) == w2
                        })
                    }
                    _ => {
                        let w2 = w.clone();
                        Box::new(move |a, b| {
                            let t = shared::takama::biome(seed, a, b);
                            snake(&format!("{t:?}")) == w2 || word(t.name()) == w2
                        })
                    }
                };
                let found = (0..=200).flat_map(|k: i32| (-k..=k).flat_map(move |a| [(a, -k), (a, k), (-k, a), (k, a)])).map(|(a, b)| (x + a * 32, z + b * 32)).find(|&(a, b)| test(a, b));
                (w.clone(), found.map(|(a, b)| (a, None, b)))
            }
            _ => return Err(usage.into()),
        };
        let (fx, fy, fz) = at.ok_or_else(|| format!("Aucun(e) {name} trouvé(e) dans les environs"))?;
        let d = (((fx - x) as f64).powi(2) + ((fz - z) as f64).powi(2)).sqrt().floor() as i32;
        self.ordres.value = Some(d);
        let y = fy.map_or("~".to_string(), |y| y.to_string());
        // G97 : comme Minecraft, les coordonnees vertes entre crochets ; un clic propose la teleportation.
        Ok(format!("{name} le plus proche : {} (à {d} blocs)", coords_link(fx, &y, fz)))
    }

    /// Le lieu de la Terre le plus proche de cette sorte (« phare »), ou de ce nom (« Zermatt »), qui y est vraiment bati.
    fn vrai_lieu(&mut self, mot: &str, lat: f64, lon: f64) -> Result<(String, Option<(i32, Option<i32>, i32)>), String> {
        use shared::planete::lieux::{table, Genre};
        const SORTES: [(&str, Genre); 23] = [
            ("village", Genre::Village), ("ville_morte", Genre::VilleMorte), ("phare", Genre::Phare), ("chateau", Genre::Chateau), ("ruine", Genre::Ruine), ("col", Genre::Col), ("moulin", Genre::Moulin), ("fort", Genre::Fort),
            ("observatoire", Genre::Observatoire), ("pont_couvert", Genre::PontCouvert), ("mine_d_or", Genre::MineDOr), ("sanctuaire", Genre::Sanctuaire), ("temple", Genre::Temple), ("gare", Genre::Gare), ("refuge", Genre::Refuge),
            ("ranch", Genre::Ranch), ("ferme", Genre::Ferme), ("monastere", Genre::Monastere), ("kofun", Genre::Kofun), ("epave", Genre::Epave), ("alpage", Genre::Alpe), ("pont_du_diable", Genre::PontDuDiable), ("vestige", Genre::Vestige),
        ];
        let t = table();
        let cle = word(mot);
        let genre = SORTES.iter().find(|s| s.0 == cle).map(|s| s.1);
        let mut choix: Vec<(f64, usize)> = match genre {
            Some(g) => [20e3, 200e3, 2000e3].into_iter().map(|r| t.autour(lat, lon, r).into_iter().filter(|(_, i)| t.lieux[*i].genre == g || g == Genre::Gare && t.lieux[*i].gare.is_some()).collect::<Vec<_>>()).find(|v| v.len() >= 6).unwrap_or_default(),
            None => {
                let d = shared::planete::globe::direction_latlon(lat, lon);
                t.lieux.iter().enumerate().filter(|(_, l)| l.gare.is_none() && word(l.nom) == cle).map(|(i, l)| ((l.d - d).length(), i)).collect()
            }
        };
        // Moins de six a deux mille kilometres : on prend sur toute la Terre.
        if let (Some(g), true) = (genre, choix.is_empty()) {
            let d = shared::planete::globe::direction_latlon(lat, lon);
            choix = t.lieux.iter().enumerate().filter(|(_, l)| l.genre == g).map(|(i, l)| ((l.d - d).length(), i)).collect();
        }
        if choix.is_empty() && genre.is_none() {
            return Err(format!("Lieu inconnu : {mot}. Un nom de ville, ou : {}", SORTES.map(|s| s.0).join(", ")));
        }
        choix.sort_by(|a, b| a.0.total_cmp(&b.0));
        let terre = self.terre().ok_or("La Terre n'est pas là")?;
        // Beaucoup n'ont pas trouve de terrain : le premier qui est bati.
        let bati = choix.iter().take(6).find_map(|(_, i)| terre.bourg(*i));
        Ok((bati.as_ref().map_or_else(|| mot.to_string(), |b| b.vrai().nom.to_string()), bati.map(|b| (b.site[0], Some(b.site[1]), b.site[2]))))
    }

    /// G97 : /profil (la commande /fetchprofile de Minecraft 26.3) : le profil d'un joueur par son nom, son
    /// identifiant ou son entite ; la reponse offre de copier le composant, de donner sa tete, de faire naitre un
    /// wara-ningyō a son image et de copier le texte de sa tete.
    pub(crate) fn cmd_fetchprofile(&mut self, id: u32, args: &[&str]) -> Result<String, String> {
        let usage = "/profil nom <nom> | id <identifiant> | entite <cible>";
        let what = cmd::plain(args.first().ok_or(usage)?);
        let rest = args.get(1..).map(|v| v.join(" ")).unwrap_or_default();
        let rest = rest.trim();
        if rest.is_empty() {
            return Err(usage.into());
        }
        let (msg, arg, profile) = match what.as_str() {
            "nom" | "name" => {
                let found = self.clients.values().find(|c| c.ready && c.name.eq_ignore_ascii_case(rest)).map(|c| (c.name.clone(), c.account));
                // Sans comptes exiges, un nom inconnu a son profil hors ligne, comme sur un serveur hors ligne.
                let found = found.or_else(|| (!self.accounts.required && shared::account::clean_name(rest) == rest).then(|| (rest.to_string(), shared::account::offline_id(rest))));
                ("Profil du nom", rest.to_string(), found.ok_or_else(|| format!("Aucun profil pour le nom {rest}"))?)
            }
            "id" => {
                let want = shared::account::parse_id(rest).ok_or_else(|| format!("Identifiant invalide : {rest}"))?;
                let found = self.clients.values().find(|c| c.ready && c.account == want).map(|c| (c.name.clone(), c.account));
                ("Profil de l'identifiant", rest.to_string(), found.ok_or_else(|| format!("Aucun profil pour l'identifiant {rest}"))?)
            }
            "entite" | "entity" => {
                let who = self.entities(id, Some(rest))?;
                let [e] = who[..] else { return Err("Une seule entité à la fois".into()) };
                let name = self.ent_name(e);
                let found = match e {
                    Ent::Player(p) => self.clients.get(&p).map(|c| (c.name.clone(), c.account)),
                    Ent::Mob(m) => self.mobs.iter().find(|x| x.id == m).and_then(|m| m.kazari.as_ref()).map(|d| d.profile.clone()).filter(|n| !n.is_empty()).map(|n| {
                        let acc = self.clients.values().find(|c| c.name == n).map_or_else(|| shared::account::offline_id(&n), |c| c.account);
                        (n, acc)
                    }),
                    Ent::Drop(_) => None,
                };
                ("Profil de l'entité", name.clone(), found.ok_or_else(|| format!("L'entité {name} n'a pas de profil"))?)
            }
            _ => return Err(usage.into()),
        };
        Ok(format!("{msg} {arg} : {}", profile_links(&profile.0, &profile.1)))
    }

    /// /batir arbre <genre> [x y z] | gabarit <nom> [x y z] [rotation] [miroir] [integrite] [graine] | kumiki
    /// <reserve> <cible> <niveaux> [x y z] (PlaceCommand : feature, template, jigsaw). Les structures du monde
    /// naissent avec lui, a leur place (`/sagasu structure`).
    pub(crate) fn cmd_place(&mut self, id: u32, args: &[&str]) -> Result<String, String> {
        let usage = "/batir arbre <genre> [x y z] | structure <nom> [x y z] | gabarit <nom> [x y z] [rotation] [miroir] [intégrité] [graine] | kumiki <réserve> <cible> <niveaux> [x y z]";
        let what = cmd::plain(args.first().ok_or(usage)?);
        let src = self.source(id);
        let here = [src.pos[0].floor() as i32, src.pos[1].floor() as i32, src.pos[2].floor() as i32];
        let at = |srv: &Server, k: usize| -> Result<[i32; 3], String> { if args.len() >= k + 3 { srv.coords(id, &args[k..k + 3]) } else { Ok(here) } };
        if self.dim != src.dim {
            self.enter(src.dim);
        }
        match what.as_str() {
            "arbre" | "feature" => {
                let w = cmd::plain(shared::selecteur::bare(args.get(1).ok_or(usage)?));
                let kind = tree_named(&w).ok_or_else(|| format!("Genre d'arbre inconnu : {w}. Choix : {}", tree_words().join(", ")))?;
                let p = at(self, 2)?;
                if !self.plant_tree(p, kind, &[], false) {
                    return Err("Pas la place pour cet arbre ici".into());
                }
                Ok(format!("Arbre {w} planté en {} {} {}", p[0], p[1], p[2]))
            }
            // Un modele garde par un hinagata (StructureTemplate) : tourne, en miroir, a l'integrite et a la graine
            // voulues, avec ses creatures.
            "gabarit" | "template" => {
                let name = *args.get(1).ok_or(usage)?;
                if !shared::hinagata::valid_name(name) {
                    return Err(format!("Nom de modèle invalide : « {name} »"));
                }
                let model = self.hinagata_model(name).ok_or_else(|| format!("Le modèle « {name} » n'existe pas"))?;
                let p = at(self, 2)?;
                let rotation = match args.get(5).map(|w| cmd::plain(w)).as_deref() {
                    None | Some("none" | "aucune" | "0") => 0,
                    Some("clockwise_90" | "horaire" | "90") => 1,
                    Some("180") => 2,
                    Some("counterclockwise_90" | "antihoraire" | "270") => 3,
                    Some(w) => return Err(format!("Rotation inconnue : {w} (0, 90, 180, 270)")),
                };
                let mirror = match args.get(6).map(|w| cmd::plain(w)).as_deref() {
                    None | Some("none" | "aucun") => 0,
                    Some("left_right" | "gauche_droite") => 1,
                    Some("front_back" | "avant_arriere") => 2,
                    Some(w) => return Err(format!("Miroir inconnu : {w} (aucun, gauche_droite, avant_arriere)")),
                };
                let integrity = args.get(7).map(|w| w.parse::<f32>().map_err(|_| format!("Nombre invalide : {w}"))).transpose()?.unwrap_or(1.0);
                if !(0.0..=1.0).contains(&integrity) {
                    return Err("L'intégrité va de 0 à 1".into());
                }
                let seed = args.get(8).map(|w| w.parse::<i64>().map_err(|_| format!("Nombre invalide : {w}"))).transpose()?.unwrap_or(0);
                let mut rng = if seed == 0 { Rng::new(self.rng.next() as u64) } else { Rng::new(seed as u64) };
                self.model_place(&model, p, mirror, rotation, integrity, &mut rng, true);
                Ok(format!("Modèle « {name} » posé en {} {} {}", p[0], p[1], p[2]))
            }
            // Un assemblage de kumiki qui pousse depuis ce point (JigsawPlacement.generateJigsaw), les kumiki changes
            // en ce qu'ils deviennent.
            "kumiki" | "jigsaw" => {
                let (pool, target) = (*args.get(1).ok_or(usage)?, *args.get(2).ok_or(usage)?);
                let w = args.get(3).ok_or(usage)?;
                let levels = w.parse::<u8>().ok().filter(|l| (1..=shared::kumiki::MAX_LEVELS).contains(l)).ok_or_else(|| format!("Niveaux : de 1 à {}, pas {w}", shared::kumiki::MAX_LEVELS))?;
                let p = at(self, 4)?;
                self.kumiki_grow(pool, target, p, levels, false)
            }
            // G73 : une structure du monde dressee depuis le chunk de ce point (PlaceCommand.placeStructure) : ni le pays
            // ni le sol ne l'empechent, mais tous ses chunks doivent etre charges.
            "structure" => {
                let w = cmd::plain(shared::selecteur::bare(args.get(1).ok_or(usage)?));
                let (_, dim) = STRUCTURES.iter().find(|s| s.0 == w).ok_or_else(|| format!("Structure inconnue : {w}. Choix : {}", STRUCTURES.map(|s| s.0).join(", ")))?;
                if *dim != src.dim {
                    return Err(format!("Pas de {w} dans ce monde"));
                }
                let kind = kind_of(&w).ok_or_else(|| format!("{w} ne se pose pas hors de sa place"))?;
                let p = at(self, 2)?;
                self.place_structure(kind, p).map(|s| format!("Structure {w} posée en {} {} {}", s[0], s[1], s[2]))
            }
            _ => Err(usage.into()),
        }
    }

    /// G73 : dresse la structure `kind` depuis le chunk du point `p` : ses blocs dans les chunks charges qu'elle
    /// touche, ses coffres garnis, ses habitants ; rend le point de son depart.
    pub(crate) fn place_structure(&mut self, kind: shared::structures::Kind, p: [i32; 3]) -> Result<[i32; 3], String> {
        let seed = self.world.graine();
        let l = shared::structures::forced_layout(seed, kind, p[0].div_euclid(16), p[2].div_euclid(16)).ok_or("La structure n'a pas pu se dresser ici")?;
        let (a0, b0, a1, b1) = shared::structures::layout_chunks(seed, &l);
        let keys: Vec<(i32, i32)> = (a0..=a1).flat_map(|x| (b0..=b1).map(move |z| (x, z))).collect();
        if keys.iter().any(|k| !self.world.chunks.contains_key(k)) {
            return Err("Ces chunks ne sont pas chargés".into());
        }
        let dim = self.dim;
        for k in keys {
            let old = &self.world.chunks[&k].c;
            let mut c = old.clone();
            let hs = shared::structures::ground_heights(&c);
            shared::structures::place_layout(&mut c, seed, k.0, k.1, &hs, &l);
            let changes: Vec<(usize, blocks::B, u8, bool)> = (0..c.b.len()).filter(|&i| c.b[i] != old.b[i] || c.m[i] != old.m[i] || c.wet_i(i) != old.wet_i(i)).map(|i| (i, c.b[i], c.m[i], c.wet_i(i))).collect();
            for (i, b, m, wet) in changes {
                let q = [k.0 * 16 + (i % 16) as i32, (i / 256) as i32, k.1 * 16 + ((i / 16) % 16) as i32];
                self.world.set(q, b, m);
                self.world.set_wet(q, wet);
                match b {
                    blocks::CHEST => {
                        self.world.chests.insert(q, shared::gen::chest_loot(dim, seed, q, m));
                    }
                    blocks::TARU if m >> 4 == shared::nojuku::BARREL_LOOT => {
                        let mut rng = shared::util::Rng::new(shared::util::hash(q[0], q[1], q[2], seed.n ^ 0x7072) as u64);
                        self.world.chests.insert(q, shared::rangement::cale(&shared::rangement::TONNEAU, shared::nojuku::barrel_loot(&mut rng)));
                    }
                    blocks::TARU if matches!(m >> 4, shared::dojo::BARREL_CORRIDOR | shared::dojo::BARREL_INTERSECTION) => {
                        let mut rng = shared::util::Rng::new(shared::util::hash(q[0], q[1], q[2], seed.n ^ 0x7072) as u64);
                        self.world.chests.insert(q, shared::rangement::cale(&shared::rangement::TONNEAU, shared::dojo::barrel_loot(m >> 4, &mut rng)));
                    }
                    blocks::DISPENSER => {
                        let mut slots = vec![None; 9];
                        slots[4] = Some(shared::items::Stack::new(shared::items::ARROW, 16));
                        self.world.chests.insert(q, slots);
                    }
                    _ => {}
                }
            }
            let folk = shared::structures::layout_residents(seed, &l, k.0, k.1);
            self.world.new_guards.extend(folk);
        }
        Ok([l.site.x, l.site.y, l.site.z])
    }

    /// /garder_charge ajouter <x z> [x z] | retirer <x z> [x z] | retirer tout | lire [x z] (ForceLoadCommand, 256
    /// chunks a la fois au plus).
    pub(crate) fn cmd_forceload(&mut self, id: u32, args: &[&str]) -> Result<String, String> {
        let usage = "/garder_charge ajouter <x z> [x z] | retirer <x z> [x z] | retirer tout | lire [x z]";
        let src = self.source(id);
        let dim = src.dim;
        let op = cmd::plain(args.first().ok_or(usage)?);
        let col = |srv: &Server, k: usize| -> Result<(i32, i32), String> {
            let a = args.get(k..k + 2).ok_or(usage)?;
            let p = srv.pos3(&src, &[a[0], "~", a[1]])?;
            Ok(((p[0].floor() as i32).div_euclid(16), (p[2].floor() as i32).div_euclid(16)))
        };
        let area = |srv: &Server| -> Result<Vec<(i32, i32)>, String> {
            let a = col(srv, 1)?;
            let b = if args.len() >= 5 { col(srv, 3)? } else { a };
            let (x0, x1, z0, z1) = (a.0.min(b.0), a.0.max(b.0), a.1.min(b.1), a.1.max(b.1));
            let n = (x1 - x0 + 1) as i64 * (z1 - z0 + 1) as i64;
            if n > 256 {
                return Err(format!("Trop de chunks à la fois : {n} (256 au plus)"));
            }
            Ok((x0..=x1).flat_map(|x| (z0..=z1).map(move |z| (x, z))).collect())
        };
        match op.as_str() {
            "ajouter" | "add" => {
                let list = area(self)?;
                let fresh: Vec<(i32, i32)> = list.into_iter().filter(|k| self.ordres.forced.insert((dim, k.0, k.1))).collect();
                if fresh.is_empty() {
                    return Err("Ces chunks étaient déjà gardés chargés".into());
                }
                if self.dim != dim {
                    self.enter(dim);
                }
                for k in &fresh {
                    self.world.ensure(*k);
                }
                self.save_ordres();
                self.ordres.value = Some(fresh.len() as i32);
                Ok(format!("{} chunk(s) gardé(s) chargé(s)", fresh.len()))
            }
            "retirer" | "remove" => {
                let n = if matches!(args.get(1).map(|w| cmd::plain(w)).as_deref(), Some("tout" | "all")) {
                    let before = self.ordres.forced.len();
                    self.ordres.forced.retain(|f| f.0 != dim);
                    before - self.ordres.forced.len()
                } else {
                    area(self)?.into_iter().filter(|k| self.ordres.forced.remove(&(dim, k.0, k.1))).count()
                };
                if n == 0 {
                    return Err("Aucun de ces chunks n'était gardé chargé".into());
                }
                self.save_ordres();
                self.ordres.value = Some(n as i32);
                Ok(format!("{n} chunk(s) libéré(s)"))
            }
            "lire" | "query" => {
                if args.len() >= 3 {
                    let k = col(self, 1)?;
                    let on = self.ordres.forced.contains(&(dim, k.0, k.1));
                    self.ordres.value = Some(on as i32);
                    return if on { Ok(format!("Le chunk {} {} est gardé chargé", k.0, k.1)) } else { Err(format!("Le chunk {} {} n'est pas gardé chargé", k.0, k.1)) };
                }
                let list: Vec<String> = self.ordres.forced.iter().filter(|f| f.0 == dim).map(|f| format!("[{}, {}]", f.1, f.2)).collect();
                self.ordres.value = Some(list.len() as i32);
                Ok(if list.is_empty() { "Aucun chunk gardé chargé dans ce monde".into() } else { format!("{} chunk(s) gardé(s) : {}", list.len(), list.join(", ")) })
            }
            _ => Err(usage.into()),
        }
    }

    /// /rythme lire | rythme <1..10000> | geler | reprendre | pas [n|stop] | sprint <duree|stop> (TickCommand).
    pub(crate) fn cmd_tick(&mut self, args: &[&str]) -> Result<String, String> {
        let usage = "/rythme lire | rythme <ticks par seconde> | geler | reprendre | pas [n|stop] | sprint <durée|stop>";
        let p = &mut self.ordres.pace;
        match cmd::plain(args.first().ok_or(usage)?).as_str() {
            "lire" | "query" => {
                let state = if p.sprint > 0 { "en course" } else if p.frozen { "gelé" } else { "en marche" };
                Ok(format!("Le serveur est {state} : {:.1} ticks par seconde voulus, {:.1} tenus, {:.2} ms par tick", p.tps(), self.tps, self.mspt))
            }
            "rythme" | "rate" => {
                let r: f64 = args.get(1).ok_or(usage)?.parse().map_err(|_| "Un nombre de ticks par seconde".to_string())?;
                if !(1.0..=10000.0).contains(&r) {
                    return Err("Le rythme va de 1 à 10 000 ticks par seconde".into());
                }
                p.rate = r;
                Ok(format!("Rythme : {r} ticks par seconde"))
            }
            "geler" | "freeze" => {
                p.frozen = true;
                Ok("Le monde est gelé".into())
            }
            "reprendre" | "unfreeze" => {
                p.frozen = false;
                p.steps = 0;
                Ok("Le monde reprend".into())
            }
            "pas" | "step" => {
                if matches!(args.get(1).map(|w| cmd::plain(w)).as_deref(), Some("stop")) {
                    p.steps = 0;
                    return Ok("Pas arrêtés".into());
                }
                if !p.frozen {
                    return Err("On n'avance pas à pas qu'un monde gelé".into());
                }
                let n = match args.get(1) {
                    Some(w) => shared::selecteur::ticks(w).ok_or_else(|| format!("Durée invalide : {w}"))?,
                    None => 1,
                }
                .clamp(1, 1_000_000) as u32;
                p.steps = n;
                Ok(format!("{n} tick(s) à faire"))
            }
            "sprint" => {
                if matches!(args.get(1).map(|w| cmd::plain(w)).as_deref(), Some("stop")) {
                    if p.sprint == 0 {
                        return Err("Pas de course en cours".into());
                    }
                    p.sprint = 0;
                    return Ok(self.sprint_report());
                }
                let w = args.get(1).ok_or(usage)?;
                let n = shared::selecteur::ticks(w).ok_or_else(|| format!("Durée invalide : {w}"))?.clamp(1, i32::MAX as i64) as u64;
                p.sprint = n;
                p.sprint_from = Some((std::time::Instant::now(), self.tick));
                Ok(format!("Course de {n} ticks"))
            }
            _ => Err(usage.into()),
        }
    }

    /// Le bilan d'une course (`/rythme sprint`).
    pub(crate) fn sprint_report(&mut self) -> String {
        let Some((t0, k0)) = self.ordres.pace.sprint_from.take() else { return String::new() };
        let (n, s) = (self.tick - k0, t0.elapsed().as_secs_f64().max(1e-6));
        format!("Course finie : {n} ticks en {s:.2} s ({:.0} ticks par seconde, {:.2} ms par tick)", n as f64 / s, s * 1000.0 / n.max(1) as f64)
    }

    /// Ou en est le rythme pour ce tick : vrai si le monde est gele (sauf un pas a faire).
    pub(crate) fn frozen_now(&mut self) -> bool {
        let p = &mut self.ordres.pace;
        if !p.frozen {
            return false;
        }
        if p.steps > 0 {
            p.steps -= 1;
            return false;
        }
        true
    }

    /// /remplir_biome <x y z> <x y z> <pays> [remplacer <pays>] (FillBiomeCommand, par cases de 4 x 4 colonnes).
    pub(crate) fn cmd_fillbiome(&mut self, id: u32, args: &[&str]) -> Result<String, String> {
        let usage = "/remplir_biome <x y z> <x y z> <pays> [remplacer <pays>]";
        if args.len() < 7 {
            return Err(usage.into());
        }
        if self.source(id).dim != shared::terre::JAPON {
            return Err("Seuls les pays de la surface se changent".into());
        }
        let a = self.coords(id, &args[0..3])?;
        let b = self.coords(id, &args[3..6])?;
        let to = pays_from(args[6]).ok_or_else(|| format!("Pays inconnu : {}", args[6]))?;
        let only = match args.get(7).map(|w| cmd::plain(w)).as_deref() {
            Some("remplacer" | "replace") => Some(pays_from(args.get(8).ok_or(usage)?).ok_or_else(|| format!("Pays inconnu : {}", args[8]))?),
            _ => None,
        };
        let (x0, x1) = (a[0].min(b[0]).div_euclid(4), a[0].max(b[0]).div_euclid(4));
        let (z0, z1) = (a[2].min(b[2]).div_euclid(4), a[2].max(b[2]).div_euclid(4));
        let cells = (x1 - x0 + 1) as i64 * (z1 - z0 + 1) as i64;
        let limit = self.game.get(shared::gamerules::MAX_BLOCK_MODIFICATIONS) as i64;
        if cells * 64 > limit {
            return Err(format!("Trop de cases : {cells} (la règle blocs_par_commande en permet {})", limit / 64));
        }
        let seed = self.world.graine();
        let mut changed = Vec::new();
        for x in x0..=x1 {
            for z in z0..=z1 {
                let now = shared::gen::pays_at(seed, x * 4, z * 4);
                if only.is_some_and(|o| o != now) || now == to {
                    continue;
                }
                let natural = shared::gen::natural_pays(seed, x * 4, z * 4) == to;
                shared::gen::set_pays(seed, (x, z), (!natural).then_some(to));
                changed.push((x, z, if natural { u32::MAX } else { to.numero() }));
            }
        }
        if changed.is_empty() {
            return Err("Aucune case n'a changé de pays".into());
        }
        self.ordres.pays = shared::gen::pays_cells(seed);
        self.save_ordres();
        let n = changed.len();
        for c in self.clients.values().filter(|c| c.ready) {
            c.send(ServerMsg::Biomes { cells: changed.clone(), reset: false });
        }
        self.ordres.value = Some(n as i32 * 64);
        Ok(format!("{n} case(s) de 4 x 4 deviennent « {} »", to.name()))
    }

    /// Remet les pays changes d'un monde, au demarrage.
    pub(crate) fn install_pays(&mut self) {
        let seed = self.world.graine();
        shared::gen::clear_pays(seed);
        for (x, z, k) in self.ordres.pays.clone() {
            shared::gen::set_pays(seed, (x, z), shared::pays::Pays::du_numero(k));
        }
    }

    /// Les pays changes, pour un joueur qui arrive.
    pub(crate) fn pays_msg(&self) -> ServerMsg {
        ServerMsg::Biomes { cells: shared::gen::pays_cells(self.world.graine()), reset: true }
    }

    /// /disperser <x z> <ecart> <portee> <equipes vrai|faux> <cibles> [sous <y>] (SpreadPlayersCommand).
    pub(crate) fn cmd_spread(&mut self, id: u32, args: &[&str]) -> Result<String, String> {
        let usage = "/disperser <x z> <écart> <portée> <équipes vrai|faux> <cibles> [sous <y>]";
        if args.len() < 6 {
            return Err(usage.into());
        }
        let src = self.source(id);
        let c = self.pos3(&src, &[args[0], "~", args[1]])?;
        let num = |w: &str| w.parse::<f64>().map_err(|_| format!("Nombre invalide : {w}"));
        let (gap, range) = (num(args[2])?.max(0.0), num(args[3])?);
        if range < gap + 1.0 {
            return Err("La portée doit dépasser l'écart d'au moins 1".into());
        }
        let teams = matches!(cmd::plain(args[4]).as_str(), "vrai" | "true" | "oui");
        let who = self.entities(id, Some(args[5]))?;
        let below = match args.get(6).map(|w| cmd::plain(w)).as_deref() {
            Some("sous" | "under") => Some(args.get(7).ok_or(usage)?.parse::<i32>().map_err(|_| "sous <y>".to_string())?),
            _ => None,
        };
        // Les groupes : une equipe va ensemble ; sans equipes, chacun seul.
        let mut groups: BTreeMap<String, Vec<Ent>> = BTreeMap::new();
        for (k, e) in who.iter().enumerate() {
            let key = if teams { self.ent_team(*e).unwrap_or_else(|| format!("#{k}")) } else { format!("#{k}") };
            groups.entry(key).or_default().push(*e);
        }
        if self.dim != src.dim {
            self.enter(src.dim);
        }
        let n = groups.len();
        let mut spots: Vec<[f64; 3]> = Vec::new();
        'tries: for _ in 0..10_000 {
            spots.clear();
            for _ in 0..n {
                let mut ok = None;
                for _ in 0..50 {
                    let x = c[0] + (self.rng.f() as f64 * 2.0 - 1.0) * range;
                    let z = c[2] + (self.rng.f() as f64 * 2.0 - 1.0) * range;
                    let (bx, bz) = (x.floor() as i32, z.floor() as i32);
                    // L'ecart se mesure entre les places ou l'on pose vraiment (le milieu des blocs).
                    let (cx, cz) = (bx as f64 + 0.5, bz as f64 + 0.5);
                    if spots.iter().any(|s| ((s[0] - cx).powi(2) + (s[2] - cz).powi(2)).sqrt() < gap) {
                        continue;
                    }
                    self.world.ensure((bx.div_euclid(16), bz.div_euclid(16)));
                    let top = match below {
                        Some(y) => (1..y.min(self.world.haut(bx, bz))).rev().find(|&yy| self.world.get([bx, yy, bz]).is_some_and(|(b, m)| blocks::solid(b, m)) && self.world.get([bx, yy + 1, bz]).is_some_and(|x| x.0 == AIR) && self.world.get([bx, yy + 2, bz]).is_some_and(|x| x.0 == AIR)),
                        None => self.top_solid(bx, bz),
                    };
                    let Some(y) = top else { continue };
                    // Ni lave ni eau sous les pieds.
                    if self.world.get([bx, y, bz]).is_some_and(|(b, _)| matches!(b, blocks::WATER | blocks::LAVA)) {
                        continue;
                    }
                    ok = Some([bx as f64 + 0.5, y as f64 + 1.0, bz as f64 + 0.5]);
                    break;
                }
                match ok {
                    Some(p) => spots.push(p),
                    None => continue 'tries,
                }
            }
            break;
        }
        if spots.len() < n {
            return Err(format!("Pas assez de place pour disperser {n} groupe(s) ici (portée trop petite ?)"));
        }
        for (g, at) in groups.values().zip(&spots) {
            for e in g {
                self.move_ent(*e, *at, src.dim, None);
            }
        }
        self.ordres.value = Some(who.len() as i32);
        Ok(format!("{} entité(s) dispersée(s) en {n} groupe(s) autour de {:.1} {:.1}", who.len(), c[0], c[2]))
    }

    /// /monter <cible> monter <vehicule> | <cible> descendre (RideCommand).
    pub(crate) fn cmd_ride(&mut self, id: u32, args: &[&str]) -> Result<String, String> {
        let usage = "/monter <cible> monter <véhicule> | /monter <cible> descendre";
        let rider = self.entities(id, args.first().copied())?;
        if rider.len() != 1 {
            return Err("Une seule entité monte à la fois".into());
        }
        let r = rider[0];
        match cmd::plain(args.get(1).ok_or(usage)?).as_str() {
            "monter" | "mount" => {
                let v = self.entities(id, args.get(2).copied())?;
                let Some(Ent::Mob(v)) = v.first().copied() else { return Err("On ne monte pas sur un joueur".into()) };
                if r == Ent::Mob(v) {
                    return Err("Une entité ne se monte pas elle-même".into());
                }
                let riding = match r {
                    Ent::Player(p) => self.clients.get(&p).and_then(|c| c.riding),
                    Ent::Mob(m) => self.mobs.iter().find(|x| x.id == m).and_then(|x| x.seat),
                    Ent::Drop(_) => return Err("Un objet ne monte pas".into()),
                };
                if riding.is_some() {
                    return Err(format!("{} est déjà monté", self.ent_name(r)));
                }
                // Pas de boucle : le vehicule ne doit pas deja porter le cavalier, de pres ou de loin.
                let mut up = Some(v);
                while let Some(u) = up {
                    if Ent::Mob(u) == r {
                        return Err("Ce serait une boucle de montures".into());
                    }
                    up = self.mobs.iter().find(|x| x.id == u).and_then(|x| x.seat);
                }
                if self.mobs.iter().find(|m| m.id == v).is_none_or(|m| m.ride.seats.len() >= mk::seats(m.kind).max(1)) {
                    return Err("Plus de place sur ce véhicule".into());
                }
                match r {
                    Ent::Player(p) => self.set_ride(p, Some(v)),
                    Ent::Mob(m) => {
                        if let Some(x) = self.mobs.iter_mut().find(|x| x.id == v) {
                            x.ride.seats.push(crate::bateau::Seat::Mob(m));
                        }
                        if let Some(x) = self.mobs.iter_mut().find(|x| x.id == m) {
                            x.seat = Some(v);
                        }
                        self.announce_seats(v);
                    }
                    Ent::Drop(_) => {}
                }
                Ok(format!("{} monte sur {}", self.ent_name(r), self.ent_name(Ent::Mob(v))))
            }
            "descendre" | "dismount" => {
                match r {
                    Ent::Player(p) => {
                        let Some(v) = self.clients.get(&p).and_then(|c| c.riding) else { return Err("Il n'est monté sur rien".into()) };
                        self.set_ride(p, None);
                        self.sur_le_quai(p, v);
                    }
                    Ent::Mob(m) => {
                        let Some(v) = self.mobs.iter().find(|x| x.id == m).and_then(|x| x.seat) else { return Err("Elle n'est montée sur rien".into()) };
                        if let Some(x) = self.mobs.iter_mut().find(|x| x.id == v) {
                            x.ride.seats.retain(|s| *s != crate::bateau::Seat::Mob(m));
                        }
                        if let Some(x) = self.mobs.iter_mut().find(|x| x.id == m) {
                            x.seat = None;
                        }
                        self.announce_seats(v);
                    }
                    Ent::Drop(_) => return Err("Un objet ne monte pas".into()),
                }
                Ok(format!("{} descend", self.ent_name(r)))
            }
            _ => Err(usage.into()),
        }
    }

    /// /tourner <cibles> <lacet> <tangage> | facing <x y z> | facing entity <cible> [eyes|feet] (RotateCommand).
    pub(crate) fn cmd_rotate(&mut self, id: u32, args: &[&str]) -> Result<String, String> {
        let usage = "/tourner <cibles> <lacet> <tangage> | facing <x y z> | facing entity <cible> [eyes|feet]";
        let who = self.entities(id, args.first().copied())?;
        let src = self.source(id);
        let rest = &args[1..];
        let mut n = 0;
        for e in who.clone() {
            let now = self.ent_rot(e);
            let rot = match rest.first().map(|w| cmd::plain(w)).as_deref() {
                None => return Err(usage.into()),
                Some("facing" | "face") => {
                    let from = Vec3::from(self.ent_pos(e).ok_or("Entité introuvable")?) + Vec3::Y * self.ent_eye(e);
                    if matches!(rest.get(1).map(|w| cmd::plain(w)).as_deref(), Some("entity" | "entite")) {
                        let t = *self.entities(id, rest.get(2).copied())?.first().ok_or("Aucune entité")?;
                        let lift = if matches!(rest.get(3).map(|w| cmd::plain(w)).as_deref(), Some("eyes" | "yeux")) { self.ent_eye(t) } else { 0.0 };
                        look_at(from, Vec3::from(self.ent_pos(t).ok_or("Entité introuvable")?) + Vec3::Y * lift)
                    } else {
                        look_at(from, Vec3::from(self.pos3(&src, rest.get(1..4).ok_or(usage)?)?))
                    }
                }
                Some(_) => crate::executer::rotation(now, rest[0], rest.get(1).copied().unwrap_or("~"))?,
            };
            match e {
                Ent::Player(p) => {
                    if let Some(c) = self.clients.get_mut(&p) {
                        let (yaw, pitch) = from_mc(rot);
                        (c.yaw, c.pitch, c.moved) = (yaw, pitch, true);
                        c.send(ServerMsg::Look { yaw, pitch });
                        n += 1;
                    }
                }
                Ent::Mob(m) => {
                    if let Some(x) = self.mobs.iter_mut().find(|x| x.id == m) {
                        x.yaw = from_mc(rot).0;
                        let (pos, yaw) = (x.pos.to_array(), x.yaw);
                        self.broadcast(ServerMsg::MobPos { id: m, pos, yaw }, None);
                        n += 1;
                    }
                }
                Ent::Drop(_) => {}
            }
        }
        if n == 0 {
            return Err("Rien à tourner".into());
        }
        self.ordres.value = Some(n);
        Ok(format!("{} tourné(s)", self.ent_names(&who)))
    }

    /// /blesser <cible> <degats> [genre] [by <entite>] (DamageCommand).
    pub(crate) fn cmd_damage(&mut self, id: u32, args: &[&str]) -> Result<String, String> {
        let usage = "/blesser <cible> <dégâts> [genre] [by <entité>]";
        let who = self.entities(id, args.first().copied())?;
        if who.len() != 1 {
            return Err("Une seule entité à la fois".into());
        }
        let amount: f64 = args.get(1).ok_or(usage)?.parse().map_err(|_| "Des dégâts en nombre".to_string())?;
        if amount < 0.0 {
            return Err("Les dégâts ne sont pas négatifs".into());
        }
        let k = match args.get(2) {
            Some(w) if !matches!(cmd::plain(w).as_str(), "by" | "par") => {
                let w = cmd::plain(shared::selecteur::bare(w));
                DAMAGE.iter().position(|d| d.0 == w || d.1 == w).ok_or_else(|| format!("Genre inconnu : {w}. Choix : {}", DAMAGE.map(|d| d.0).join(", ")))?
            }
            _ => 0,
        };
        let by_at = args.iter().position(|w| matches!(cmd::plain(w).as_str(), "by" | "par"));
        let by = by_at.map(|i| self.entities(id, args.get(i + 1).copied())).transpose()?.and_then(|l| l.first().copied());
        let target = who[0];
        let from = by.and_then(|b| self.ent_pos(b)).map(Vec3::from);
        match target {
            Ent::Player(p) => {
                let at = Vec3::from(self.clients.get(&p).ok_or("Joueur introuvable")?.pos);
                let knock = from.map_or(Vec3::ZERO, |f| Vec3::new(at.x - f.x, 0.0, at.z - f.z).normalize_or_zero());
                let struck = self.hurt(p, amount, dmg_of(k), knock, false, shared::proto::blow::PLAIN);
                if matches!(struck, crate::Struck::Missed) {
                    return Err("Le coup n'a pas porté".into());
                }
            }
            Ent::Mob(m) => {
                let killer = by.and_then(|b| if let Ent::Player(p) = b { Some(p) } else { None });
                let (armor, tough) = {
                    let x = self.mobs.iter().find(|x| x.id == m).ok_or("Créature introuvable")?;
                    crate::mobs::montures::defense(&self.world, x)
                };
                let bypass = matches!(k, 10 | 11 | 12 | 8 | 9);
                let x = self.mobs.iter_mut().find(|x| x.id == m).unwrap();
                let d = if bypass { amount } else { items::mitigate(amount, armor, tough) };
                x.hp -= d;
                x.hurt_cd = 0.35;
                if let Some(p) = killer {
                    x.slayer = Some((p, 0));
                }
                if let Some(f) = from {
                    let away = Vec3::new(x.pos.x - f.x, 0.0, x.pos.z - f.z).normalize_or_zero();
                    x.vel += (away * 7.0 + Vec3::Y * 5.0) * shared::physics::ELAN;
                }
                self.broadcast(ServerMsg::MobHurt { id: m }, None);
            }
            Ent::Drop(d) => {
                self.drops.retain(|x| x.id != d);
                self.broadcast(ServerMsg::DropRemove { id: d }, None);
            }
        }
        Ok(format!("{} blessé de {amount}", self.ent_name(target)))
    }

    /// /posseder [cible] [joueur] (SpectateCommand) : le joueur, spectateur, voit par les yeux de la cible ; sans
    /// cible, il revient a lui.
    pub(crate) fn cmd_spectate(&mut self, id: u32, args: &[&str]) -> Result<String, String> {
        let viewer = match args.get(1) {
            Some(w) => *self.targets(id, Some(w))?.first().ok_or("Personne")?,
            None => self.source(id).who.and_then(|w| if let Ent::Player(p) = w { Some(p) } else { None }).ok_or("Seul un joueur possède")?,
        };
        let c = self.clients.get(&viewer).ok_or("Joueur introuvable")?;
        let (vname, vdim) = (c.name.clone(), c.dim);
        if c.mode != shared::rules::SPECTATOR {
            return Err(format!("{vname} n'est pas spectateur"));
        }
        let Some(w) = args.first() else {
            c.send(ServerMsg::Spectate { target: None });
            self.ordres.spectating.remove(&viewer);
            return Ok(format!("{vname} revient à lui"));
        };
        let t = self.entities(id, Some(w))?;
        let t = *t.first().ok_or("Aucune entité")?;
        if t == Ent::Player(viewer) {
            return Err("On ne se possède pas soi-même".into());
        }
        let target = match t {
            Ent::Mob(m) => (true, m),
            Ent::Player(p) => (false, p),
            Ent::Drop(_) => return Err("On ne voit pas par les yeux d'un objet".into()),
        };
        if self.ent_dim(t) != vdim {
            let (to, dim) = (self.ent_pos(t).unwrap_or_default(), self.ent_dim(t));
            self.move_ent(Ent::Player(viewer), to, dim, None);
        }
        if let Some(c) = self.clients.get(&viewer) {
            c.send(ServerMsg::Spectate { target: Some(target) });
        }
        self.ordres.spectating.insert(viewer, t);
        Ok(format!("{} voit par les yeux de {}", self.clients[&viewer].name, self.ent_name(t)))
    }

    /// Les possessions qui finissent : la cible disparue, ou le joueur qui n'est plus spectateur.
    pub(crate) fn spectate_tick(&mut self) {
        if self.ordres.spectating.is_empty() {
            return;
        }
        let ended: Vec<u32> = self
            .ordres
            .spectating
            .iter()
            .filter(|(v, t)| self.clients.get(v).is_none_or(|c| c.mode != shared::rules::SPECTATOR) || self.ent_pos(**t).is_none() || matches!(t, Ent::Mob(m) if self.mobs.iter().any(|x| x.id == *m && x.hp <= 0.0)))
            .map(|(v, _)| *v)
            .collect();
        for v in ended {
            self.ordres.spectating.remove(&v);
            if let Some(c) = self.clients.get(&v) {
                c.send(ServerMsg::Spectate { target: None });
            }
        }
    }

    /// /omikuji valeur|lancer <a..b> [suite] | reinit <suite|*> [graine] [monde vrai|faux] [suite vrai|faux]
    /// (RandomCommand : `lancer` le dit a tous, `valeur` a soi seulement).
    pub(crate) fn cmd_random(&mut self, name: &str, args: &[&str]) -> Result<String, String> {
        let usage = "/omikuji valeur|lancer <a..b> [suite] | reinit <suite|*> [graine]";
        let op = cmd::plain(args.first().ok_or(usage)?);
        match op.as_str() {
            "valeur" | "value" | "lancer" | "roll" => {
                let r = shared::selecteur::Range::parse(args.get(1).ok_or(usage)?)?;
                let (lo, hi) = (r.min.unwrap_or(i32::MIN as f64) as i64, r.max.unwrap_or(i32::MAX as f64) as i64);
                if hi <= lo {
                    return Err("Il faut au moins deux valeurs possibles".into());
                }
                if hi - lo > i32::MAX as i64 - 1 {
                    return Err("L'écart est trop grand".into());
                }
                let span = (hi - lo + 1) as u64;
                let v = match args.get(2) {
                    Some(seq) => {
                        let seed = self.world.graine().n as u64;
                        let st = self.ordres.sequences.entry(seq.to_string()).or_insert_with(|| seed ^ seq.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3)));
                        let r = next(st);
                        lo + (r % span) as i64
                    }
                    None => lo + (self.rng.f() as f64 * span as f64).floor().min(span as f64 - 1.0) as i64,
                };
                if args.get(2).is_some() {
                    self.save_ordres();
                }
                self.ordres.value = Some(v as i32);
                if op.starts_with('l') || op == "roll" {
                    let line = format!("🎴 {name} tire l'omikuji : {v} (entre {lo} et {hi})");
                    self.broadcast_all(ServerMsg::Chat { text: line, kind: shared::proto::chat::INFO }, None);
                    return Ok(String::new());
                }
                Ok(format!("Omikuji : {v} (entre {lo} et {hi})"))
            }
            "reinit" | "reset" => {
                let w = args.get(1).ok_or(usage)?;
                let seed = args.get(2).map(|s| s.parse::<i64>().map_err(|_| format!("Graine invalide : {s}"))).transpose()?;
                let with_world = !matches!(args.get(3).map(|w| cmd::plain(w)).as_deref(), Some("faux" | "false"));
                let base = |srv: &Server, k: &str| -> u64 {
                    let mut s = seed.unwrap_or(0) as u64;
                    if with_world {
                        s ^= srv.world.graine().n as u64;
                    }
                    if !matches!(args.get(4).map(|w| cmd::plain(w)).as_deref(), Some("faux" | "false")) {
                        s ^= k.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3));
                    }
                    s
                };
                let n = if *w == "*" {
                    let keys: Vec<String> = self.ordres.sequences.keys().cloned().collect();
                    for k in &keys {
                        let v = base(self, k);
                        self.ordres.sequences.insert(k.clone(), v);
                    }
                    keys.len()
                } else {
                    let v = base(self, w);
                    self.ordres.sequences.insert(w.to_string(), v);
                    1
                };
                self.save_ordres();
                self.ordres.value = Some(n as i32);
                Ok(format!("{n} suite(s) de tirages remise(s) à zéro"))
            }
            _ => Err(usage.into()),
        }
    }

    /// /chrono creer|interroger|redemarrer|retirer <id> [echelle] (StopwatchCommand : le temps reel, en secondes).
    pub(crate) fn cmd_stopwatch(&mut self, args: &[&str]) -> Result<String, String> {
        let usage = "/chrono creer|interroger|redemarrer|retirer <id> [échelle]";
        let op = cmd::plain(args.first().ok_or(usage)?);
        let key = args.get(1).ok_or(usage)?.to_string();
        match op.as_str() {
            "creer" | "create" => {
                if self.ordres.watches.contains_key(&key) {
                    return Err(format!("Le chrono {key} existe déjà"));
                }
                self.ordres.watches.insert(key.clone(), now_ms());
                self.save_ordres();
                Ok(format!("Chrono {key} lancé"))
            }
            "interroger" | "query" | "lire" => {
                let t0 = *self.ordres.watches.get(&key).ok_or_else(|| format!("Pas de chrono {key}"))?;
                let s = now_ms().saturating_sub(t0) as f64 / 1000.0;
                let scale = args.get(2).map(|w| w.parse::<f64>().map_err(|_| format!("Échelle invalide : {w}"))).transpose()?.unwrap_or(1.0);
                self.ordres.value = Some((s * scale).floor().clamp(i32::MIN as f64, i32::MAX as f64) as i32);
                Ok(format!("Chrono {key} : {s:.3} s"))
            }
            "redemarrer" | "restart" => {
                let t = self.ordres.watches.get_mut(&key).ok_or_else(|| format!("Pas de chrono {key}"))?;
                *t = now_ms();
                self.save_ordres();
                Ok(format!("Chrono {key} remis à zéro"))
            }
            "retirer" | "remove" => {
                self.ordres.watches.remove(&key).ok_or_else(|| format!("Pas de chrono {key}"))?;
                self.save_ordres();
                Ok(format!("Chrono {key} retiré"))
            }
            _ => Err(usage.into()),
        }
    }

    /// /calcul <expression> : le resultat (arrondi vers le bas) est la valeur de la commande, pour `/executer
    /// stocker`.
    pub(crate) fn cmd_compute(&mut self, args: &[&str]) -> Result<String, String> {
        let text = args.join(" ");
        if text.trim().is_empty() {
            return Err("/calcul <expression>, par exemple /calcul ($Aiko:pts + 3) * 2".into());
        }
        let scores = &self.scores;
        let v = calc(&text, &|name, obj| scores.objectives.get(obj).and_then(|t| t.get(name)).map(|v| *v as f64))?;
        self.ordres.value = Some(v.floor().clamp(i32::MIN as f64, i32::MAX as f64) as i32);
        Ok(format!("{text} = {}", if v.fract() == 0.0 { format!("{v:.0}") } else { format!("{v}") }))
    }

    /// /geste <cibles> [main|main_gauche] (SwingCommand) : le geste du bras.
    pub(crate) fn cmd_swing(&mut self, id: u32, args: &[&str]) -> Result<String, String> {
        let who = self.entities(id, args.first().copied())?;
        let mut n = 0;
        for e in &who {
            match e {
                Ent::Player(p) => {
                    let Some(dim) = self.clients.get(p).map(|c| c.dim) else { continue };
                    for c in self.clients.values().filter(|c| c.ready && c.dim == dim) {
                        c.send(ServerMsg::PlayerAct { id: *p, act: shared::proto::act::SWING });
                    }
                    n += 1;
                }
                // Les creatures n'ont pas de bras qui se leve a part : seul le joueur fait le geste.
                Ent::Mob(_) | Ent::Drop(_) => {}
            }
        }
        if n == 0 {
            return Err("Personne pour faire le geste (seuls les joueurs en font)".into());
        }
        self.ordres.value = Some(n);
        Ok(format!("{} fait le geste", self.ent_names(&who)))
    }

    /// /dialogue montrer <cibles> <JSON> | effacer <cibles> (DialogCommand) : `{"titre": …, "texte": … ou [...],
    /// "boutons": [{"texte": …, "commande": "/…"}]}` (les mots anglais `title`, `body`, `actions`, `label`, `command`
    /// valent aussi) ; un simple texte fait une boite a un seul titre.
    pub(crate) fn cmd_dialog(&mut self, id: u32, args: &[&str]) -> Result<String, String> {
        let usage = "/dialogue montrer <cibles> <JSON> | effacer <cibles> | actions_rapides <JSON>|effacer";
        let op = cmd::plain(args.first().ok_or(usage)?);
        if matches!(op.as_str(), "actions_rapides" | "quick_actions") {
            // G21 : la boite des actions rapides (le tag de dialogues quick_actions) : la touche G l'ouvre.
            let raw = args.get(1..).map(|v| v.join(" ")).unwrap_or_default();
            if raw.trim().is_empty() || matches!(cmd::plain(raw.trim()).as_str(), "effacer" | "clear") {
                self.ordres.quick_actions = None;
                return Ok("Actions rapides retirées".into());
            }
            self.ordres.quick_actions = Some(raw);
            return Ok("Actions rapides choisies (touche G)".into());
        }
        let who = self.targets(id, args.get(1))?;
        match op.as_str() {
            "effacer" | "clear" => {
                for w in &who {
                    self.ordres.dialogs.remove(w);
                    if let Some(c) = self.clients.get(w) {
                        c.send(ServerMsg::Dialog { title: String::new(), lines: Vec::new(), buttons: Vec::new() });
                    }
                }
                Ok(format!("Boîte fermée pour {} joueur(s)", who.len()))
            }
            "montrer" | "show" => {
                let raw = args.get(2..).map(|v| v.join(" ")).filter(|t| !t.is_empty()).ok_or(usage)?;
                let v = shared::snbt::parse(&raw).unwrap_or(serde_json::Value::String(raw.clone()));
                let get = |keys: &[&str]| keys.iter().find_map(|k| v.get(*k)).cloned();
                let (title, lines, buttons) = match &v {
                    serde_json::Value::String(s) => (s.clone(), Vec::new(), Vec::new()),
                    _ => {
                        let title = get(&["titre", "title"]).map(|t| self.rich(id, &t.to_string())).unwrap_or_default();
                        let lines: Vec<String> = match get(&["texte", "body"]) {
                            Some(serde_json::Value::Array(a)) => a.iter().map(|l| self.rich(id, &l.to_string())).collect(),
                            Some(l) => vec![self.rich(id, &l.to_string())],
                            None => Vec::new(),
                        };
                        let mut buttons = Vec::new();
                        if let Some(serde_json::Value::Array(a)) = get(&["boutons", "actions", "buttons"]) {
                            for b in a {
                                let label = b.get("texte").or_else(|| b.get("label")).map(|l| self.rich(id, &l.to_string())).unwrap_or_else(|| "OK".into());
                                let command = b
                                    .get("commande")
                                    .or_else(|| b.get("command"))
                                    .or_else(|| b.get("action").and_then(|a| a.get("command")))
                                    .and_then(|c| c.as_str())
                                    .map(|c| c.trim_start_matches('/').to_string())
                                    .unwrap_or_default();
                                buttons.push((label, command));
                            }
                        }
                        (title, lines, buttons)
                    }
                };
                let title = if title.is_empty() { "…".to_string() } else { title };
                for w in &who {
                    self.ordres.dialogs.insert(*w, buttons.iter().map(|b| b.1.clone()).collect());
                    if let Some(c) = self.clients.get(w) {
                        c.send(ServerMsg::Dialog { title: title.clone(), lines: lines.clone(), buttons: buttons.iter().map(|b| b.0.clone()).collect() });
                    }
                }
                Ok(format!("Boîte montrée à {} joueur(s)", who.len()))
            }
            _ => Err(usage.into()),
        }
    }

    /// G21 : la touche des actions rapides : la boite choisie par `/dialogue actions_rapides`, sinon un mot.
    pub(crate) fn quick_actions(&mut self, id: u32) {
        match self.ordres.quick_actions.clone() {
            Some(raw) => {
                if let Err(e) = self.cmd_dialog(id, &["montrer", "@s", &raw]) {
                    self.tell(id, &e, shared::proto::chat::ERROR);
                }
            }
            None => self.tell(id, "Aucune action rapide sur ce serveur", shared::proto::chat::INFO),
        }
    }

    /// Un bouton de la boite de `/dialogue` : sa commande se lance au nom du joueur, avec ses droits.
    pub(crate) fn dialog_choice(&mut self, id: u32, button: u8) {
        let Some(cmds) = self.ordres.dialogs.remove(&id) else { return };
        let Some(line) = cmds.get(button as usize).filter(|c| !c.is_empty()).cloned() else { return };
        self.chat(id, format!("/{line}"));
    }

    /// /filtre <cibles> <effet|aucun> : un effet d'ecran (inverser, kappa, jorogumo, flou).
    pub(crate) fn cmd_filter(&mut self, id: u32, args: &[&str]) -> Result<String, String> {
        let who = self.targets(id, args.first())?;
        let w = cmd::plain(shared::selecteur::bare(args.get(1).ok_or("/filtre <cibles> <effet|aucun>")?));
        let kind = if matches!(w.as_str(), "aucun" | "clear" | "none") {
            0
        } else {
            shared::proto::FILTERS.iter().position(|f| f.0 == w || f.1 == w).map(|k| k as u8 + 1).ok_or_else(|| format!("Effet inconnu : {w}. Choix : {}, aucun", shared::proto::FILTERS.map(|f| f.0).join(", ")))?
        };
        for w in &who {
            if let Some(c) = self.clients.get(w) {
                c.send(ServerMsg::PostEffect { kind });
            }
        }
        Ok(format!("Effet d'écran pour {} joueur(s)", who.len()))
    }
}

/// Les arbres de `/batir arbre`.
pub const TREES: [(&str, shared::trees::Forme); 24] = [
    ("hinoki", shared::trees::HINOKI),
    ("grand_hinoki", shared::trees::GREAT_HINOKI),
    ("hinoki_des_marais", shared::trees::MARSH_HINOKI),
    ("shirakaba", shared::trees::SHIRAKABA),
    ("grand_shirakaba", shared::trees::TALL_SHIRAKABA),
    ("sugi", shared::trees::SUGI),
    ("sugi_mince", shared::trees::SLIM_SUGI),
    ("sugi_geant", shared::trees::GIANT_SUGI),
    ("sugi_geant_mince", shared::trees::GIANT_SLIM_SUGI),
    ("kusu", shared::trees::KUSU),
    ("kusu_geant", shared::trees::GIANT_KUSU),
    ("buisson_de_kusu", shared::trees::KUSU_BUSH),
    ("matsu", shared::trees::MATSU),
    ("keyaki", shared::trees::KEYAKI),
    ("hirugi", shared::trees::HIRUGI),
    ("grand_hirugi", shared::trees::TALL_HIRUGI),
    ("sakura", shared::trees::SAKURA),
    ("yanagi", shared::trees::YANAGI),
    ("kaede", shared::trees::KAEDE),
    ("kaede_orange", shared::trees::KAEDE_ORANGE),
    ("kaede_dore", shared::trees::KAEDE_GOLD),
    ("shiitake_geant", shared::trees::HUGE_SHIITAKE),
    ("benitengu_geant", shared::trees::HUGE_BENITENGU),
    ("satsuki", shared::trees::SATSUKI),
];

/// L'arbre que nomme un mot : ceux du Japon (`TREES`), ou l'essence d'un autre pays (`sequoia_geant`), en quatre
/// tailles (`sequoia_geant_2` : la troisieme).
pub fn tree_named(w: &str) -> Option<shared::trees::Forme> {
    use shared::woods;
    if let Some(t) = TREES.iter().find(|t| t.0 == w) {
        return Some(t.1);
    }
    woods::neuves().find_map(|e| {
        let reste = w.strip_prefix(woods::neuve(e)?.mot)?;
        let v = if reste.is_empty() { 0 } else { reste.strip_prefix('_')?.parse::<u32>().ok().filter(|v| *v < shared::trees::VARIANTES)? };
        Some(shared::trees::ailleurs(e, v))
    })
}

/// Tous les mots de `/batir arbre`.
pub fn tree_words() -> Vec<&'static str> {
    TREES.iter().map(|t| t.0).chain(shared::woods::neuves().filter_map(|e| shared::woods::neuve(e).map(|n| n.mot))).collect()
}

/// G97 : des coordonnees comme les montre Minecraft : vertes, entre crochets ; un clic propose `/tp @s x y z`, le
/// survol le dit.
pub(crate) fn coords_link(x: i32, y: &str, z: i32) -> String {
    use shared::texte::{event, EV_HOVER, EV_SUGGEST};
    let label = format!("§a[{x}, {y}, {z}]§r");
    event(EV_HOVER, "Cliquer pour s'y téléporter", &event(EV_SUGGEST, &format!("/tp @s {x} {y} {z}"), &label))
}

/// G97 : un texte vert entre crochets qu'un clic copie (la graine de /graine).
pub(crate) fn copy_link(text: &str) -> String {
    use shared::texte::{event, EV_COPY, EV_HOVER};
    event(EV_HOVER, "Cliquer pour copier", &event(EV_COPY, text, &format!("§a[{text}]§r")))
}

/// G97 : un profil et ses quatre offres (FetchProfileCommand) : copier le composant (le profil en SNBT), donner sa
/// tete, faire naitre un wara-ningyō a son image, copier le texte de sa tete.
pub(crate) fn profile_links(name: &str, account: &shared::account::Id) -> String {
    use shared::texte::{event, EV_COPY, EV_RUN};
    let words: Vec<String> = account.chunks(4).map(|c| (u32::from_be_bytes([c[0], c[1], c[2], c[3]]) as i32).to_string()).collect();
    let snbt = format!("{{name:\"{name}\",id:[I;{}]}}", words.join(","));
    let head = format!("{{\"player\":{{\"name\":\"{name}\"}},\"hat\":true}}");
    let button = |text: &str| format!("§a[{text}]§r");
    [
        format!("{name} ({})", shared::account::format_id(account)),
        event(EV_COPY, &snbt, &button("Copier le composant")),
        event(EV_RUN, &format!("/donner @s tete_de_joueur[profile={snbt}]"), &button("Donner l'objet")),
        event(EV_RUN, &format!("/invoquer mannequin ~ ~ ~ {{profile:{snbt}}}"), &button("Faire naître un wara-ningyō")),
        event(EV_COPY, &head, &button(&format!("Copier la tête de {name}"))),
    ]
    .join(" ")
}

#[cfg(test)]
mod tests_g97 {
    use super::*;

    /// G97 : /profil par le nom, l'identifiant et l'entite ; ses offres se declenchent comme des commandes ; les
    /// coordonnees de /sagasu et la graine se cliquent.
    #[test]
    fn fetchprofile_like_minecraft() {
        let mut srv = Server::new(7, None);
        let (tx, _rx) = std::sync::mpsc::channel();
        let mut c = crate::Client::new(tx, [8.5, 100.0, 8.5]);
        (c.ready, c.mode, c.name, c.account) = (true, shared::rules::CREATIVE, "Kuro".into(), shared::account::offline_id("Kuro"));
        srv.clients.insert(1, c);
        srv.rules.cheats = true;
        let by_name = srv.command(1, "Kuro", "profil nom Kuro").unwrap();
        let plain = shared::texte::strip(&by_name);
        assert!(plain.starts_with("Profil du nom Kuro : Kuro (") && plain.contains("[Donner l'objet]"), "{plain}");
        let id = shared::account::format_id(&shared::account::offline_id("Kuro"));
        assert!(shared::texte::strip(&srv.command(1, "Kuro", &format!("profil id {id}")).unwrap()).contains(&id));
        assert!(srv.command(1, "Kuro", "profil id 00000000-0000-0000-0000-000000000001").is_err());
        assert!(shared::texte::strip(&srv.command(1, "Kuro", "profil entite @s").unwrap()).starts_with("Profil de l'entité Kuro"));
        // Une entite sans profil ; un wara-ningyō a l'image de Shiro.
        srv.command(1, "Kuro", "invoquer cerf ~ ~ ~").unwrap();
        assert!(srv.command(1, "Kuro", "profil entite @e[type=cerf,limit=1]").unwrap_err().contains("n'a pas de profil"));
        // Les offres : donner la tete, faire naitre le wara-ningyō.
        let ev = shared::texte::events(&by_name);
        let run: Vec<&String> = ev.iter().filter(|e| e.2 == shared::texte::EV_RUN).map(|e| &e.3).collect();
        assert_eq!(run.len(), 2);
        for r in &run {
            srv.command(1, "Kuro", r.trim_start_matches('/')).unwrap();
        }
        let head = srv.clients[&1].inv.iter().flatten().find(|s| s.id == shared::dokuro::HITO as shared::items::Id).copied().expect("la tete");
        assert_eq!(srv.names.get(&head.art).and_then(|t| shared::dokuro::profile_label(t)).as_deref(), Some("Tête de Kuro"));
        assert!(srv.mobs.iter().any(|m| m.kind == shared::mobs::WARA_NINGYO && m.kazari.as_ref().is_some_and(|d| d.profile == "Kuro")));
        assert!(srv.command(1, "Kuro", "profil entite @e[type=mannequin,limit=1]").is_ok());
        // Les coordonnees vertes : un clic propose /tp ; la graine se copie.
        let ev = shared::texte::events(&coords_link(10, "~", -4));
        assert!(ev.iter().any(|e| e.2 == shared::texte::EV_SUGGEST && e.3 == "/tp @s 10 ~ -4"));
        assert!(ev.iter().any(|e| e.2 == shared::texte::EV_HOVER));
        let seed = srv.command(1, "Kuro", "graine").unwrap();
        assert!(shared::texte::events(&seed).iter().any(|e| e.2 == shared::texte::EV_COPY && e.3 == srv.world.full.to_string()));
    }
}

#[cfg(test)]
mod tests_g73 {
    use super::*;

    /// G73 : /batir structure dresse une structure du monde ou l'on veut (PlaceCommand) : la cabane et sa yamauba, le
    /// campement et son coffre garni ; pas de structure inconnue, ni de Yomi en surface, ni sur des chunks absents.
    #[test]
    fn place_structure_like_minecraft() {
        let mut srv = Server::new(7, None);
        let (tx, _rx) = std::sync::mpsc::channel();
        let mut c = crate::Client::new(tx, [8.5, 100.0, 8.5]);
        c.ready = true;
        c.mode = shared::rules::CREATIVE;
        srv.clients.insert(1, c);
        assert!(srv.cmd_place(1, &["structure", "cabane", "8", "70", "8"]).is_err(), "pas charge");
        assert!(srv.cmd_place(1, &["structure", "rien"]).is_err());
        assert!(srv.cmd_place(1, &["structure", "forteresse"]).is_err());
        for cx in -3..=2 {
            for cz in -3..=2 {
                srv.world.ensure((cx, cz));
            }
        }
        srv.world.new_guards.clear();
        let said = srv.cmd_place(1, &["structure", "cabane", "8", "70", "8"]).unwrap();
        assert!(said.contains("cabane"), "{said}");
        assert!(srv.world.new_guards.iter().any(|g| g.1 == shared::mobs::YAMAUBA));
        let s = srv.place_structure(shared::structures::Kind::Camp, [-20, 70, -20]).unwrap();
        assert!(srv.world.chests.iter().any(|(p, st)| (p[0] - s[0]).abs() <= 48 && (p[2] - s[2]).abs() <= 48 && st.iter().flatten().count() >= 1), "le coffre garni");
    }
}
