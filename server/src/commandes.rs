//! Les commandes ajoutees pour la parite avec Minecraft 26.3 : les selecteurs (@p, @a, @r, @s, @e), les
//! regles de jeu (/regle), /titre, /poser, /remplir, /cloner, /pointmonde et le tableau des scores.
use super::*;
use shared::commands as cmd;
use shared::gamerules as gr;

pub(crate) use crate::tableau::Scoreboard;

/// Un bloc et ses etats dans une commande (BlockStateArgument) : « nom » ou « nom[cle=valeur,...] ». Les etats
/// de Minecraft la ou Epicube garde la meme chose (sens, moitie, ouvert, alimente, charniere, age, type), et la
/// metadonnee brute partout (`etat=N`, celle que montre l'ecran F3). `mask` : les bits que les etats fixent ; un
/// filtre ne compare qu'eux, comme Minecraft ne compare que les etats nommes (BlockPredicateArgument).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct BlockArg {
    pub b: blocks::B,
    pub m: u8,
    pub mask: u8,
}

impl BlockArg {
    /// Le bloc `here` est-il celui-ci, dans les etats donnes ?
    pub(crate) fn matches(&self, here: (blocks::B, u8)) -> bool {
        here.0 == self.b && (here.1 & self.mask) == (self.m & self.mask)
    }
}

/// Lit un bloc et ses etats (voir `BlockArg`).
pub(crate) fn block_arg(word: &str) -> Result<BlockArg, String> {
    use blocks::Shape;
    let (name, states) = match word.split_once('[') {
        Some((n, rest)) => (n, rest.strip_suffix(']').ok_or_else(|| format!("Crochet non fermé : {word}"))?),
        None => (word, ""),
    };
    let b = Server::block_from(name)?;
    let shape = blocks::shape(b);
    let hinged = matches!(shape, Shape::Door | Shape::Trapdoor | Shape::Gate);
    let mut a = BlockArg { b, m: 0, mask: 0 };
    for st in states.split(',').map(str::trim).filter(|s| !s.is_empty()) {
        let (k, v) = st.split_once('=').ok_or_else(|| format!("État sans valeur : {st}"))?;
        let (k, v) = (cmd::plain(k.trim()), cmd::plain(v.trim()));
        let bad = || format!("Valeur invalide pour {k} : {v}");
        let yes = match v.as_str() {
            "true" | "vrai" | "oui" => Some(true),
            "false" | "faux" | "non" => Some(false),
            _ => None,
        };
        // Dans l'ordre de `signal::DIRS4` : +x, -x, +z, -z.
        let side = match v.as_str() {
            "east" | "est" => Some(0u8),
            "west" | "ouest" => Some(1),
            "south" | "sud" => Some(2),
            "north" | "nord" => Some(3),
            _ => None,
        };
        let top = match v.as_str() {
            "top" | "upper" | "haut" | "haute" => Some(true),
            "bottom" | "lower" | "bas" | "basse" => Some(false),
            _ => None,
        };
        let (bits, val): (u8, u8) = match k.as_str() {
            "etat" | "meta" | "m" => (0xFF, v.parse::<u8>().map_err(|_| bad())?),
            "age" | "stade" if matches!(b, blocks::WHEAT | blocks::CARROT | blocks::SOY) => (0x0F, blocks::crop_meta(v.parse::<u8>().map_err(|_| bad())?.min(blocks::CROP_RIPE))),
            "facing" | "sens" if hinged => (3 << blocks::DOOR_FACING, side.ok_or_else(bad)? << blocks::DOOR_FACING),
            "facing" | "sens" if shape == Shape::Stairs => (3, side.ok_or_else(bad)?),
            "open" | "ouvert" | "ouverte" if hinged => (blocks::DOOR_OPEN, yes.ok_or_else(bad)? as u8 * blocks::DOOR_OPEN),
            "powered" | "alimente" | "alimentee" if hinged => (blocks::DOOR_POWERED, yes.ok_or_else(bad)? as u8 * blocks::DOOR_POWERED),
            "hinge" | "charniere" if shape == Shape::Door => match v.as_str() {
                "right" | "droite" => (blocks::DOOR_HINGE, blocks::DOOR_HINGE),
                "left" | "gauche" => (blocks::DOOR_HINGE, 0),
                _ => return Err(bad()),
            },
            "half" | "moitie" if shape == Shape::Door => (blocks::DOOR_UPPER, top.ok_or_else(bad)? as u8 * blocks::DOOR_UPPER),
            "half" | "moitie" if shape == Shape::Trapdoor => (blocks::DOOR_HINGE, top.ok_or_else(bad)? as u8 * blocks::DOOR_HINGE),
            "half" | "moitie" if shape == Shape::Stairs => (4, top.ok_or_else(bad)? as u8 * 4),
            "type" if shape == Shape::Slab => (1, top.ok_or_else(bad)? as u8),
            _ => return Err(format!("État inconnu pour {name} : {k} (ou etat=N, la valeur de l'écran F3)")),
        };
        a.m = (a.m & !bits) | (val & bits);
        a.mask |= bits;
    }
    Ok(a)
}

/// G25 : la valeur d'une cle au premier niveau d'un compose SNBT simple (« cle:valeur,cle:valeur », sans les
/// accolades).
fn snbt_field<'a>(body: &'a str, keys: &[&str]) -> Option<&'a str> {
    let (mut depth, mut start, mut quote) = (0i32, 0usize, false);
    let mut parts = Vec::new();
    for (i, ch) in body.char_indices() {
        match ch {
            '"' | '\'' => quote = !quote,
            '{' | '[' if !quote => depth += 1,
            '}' | ']' if !quote => depth -= 1,
            ',' if !quote && depth == 0 => {
                parts.push(&body[start..i]);
                start = i + 1;
            }
            _ => {}
        }
    }
    parts.push(&body[start..]);
    parts.into_iter().find_map(|p| {
        let (k, v) = p.split_once(':')?;
        keys.contains(&unquote(k)).then_some(v.trim())
    })
}

/// Un mot sans ses guillemets.
fn unquote(v: &str) -> &str {
    v.trim().trim_matches(|c| c == '"' || c == '\'')
}

/// Les nombres d'une valeur SNBT (une liste, un compose), dans l'ordre.
fn snbt_nums(v: &str) -> Vec<f64> {
    v.split(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-')).filter_map(|w| w.parse().ok()).collect()
}

/// Une couleur SNBT : une liste de 3 ou 4 nombres de 0 a 1 (rouge, vert, bleu, opacite), ou un entier 0xRRGGBB
/// (0xAARRGGBB si `alpha`), comme les couleurs de Minecraft (ExtraCodecs.RGB_COLOR_CODEC, ARGB_COLOR_CODEC).
fn snbt_color(v: &str, alpha: bool) -> Result<[u8; 4], String> {
    let v = v.trim();
    if v.starts_with('[') {
        let n = snbt_nums(v);
        if n.len() < 3 {
            return Err(format!("Couleur invalide : {v}"));
        }
        let c = |x: f64| (x.clamp(0.0, 1.0) * 255.0).round() as u8;
        Ok([c(n[0]), c(n[1]), c(n[2]), n.get(3).map_or(255, |a| c(*a))])
    } else {
        let x = v.trim_end_matches(|c: char| c.is_ascii_alphabetic()).parse::<i64>().map_err(|_| format!("Couleur invalide : {v}"))? as u32;
        Ok([(x >> 16) as u8, (x >> 8) as u8, x as u8, if alpha { (x >> 24) as u8 } else { 255 }])
    }
}

/// Un bloc SNBT : un nom (« pierre[sens=nord] »), ou {Name:"...",Properties:{cle:"valeur"}}, mis dans la forme que
/// lit `block_arg`.
fn snbt_block(raw: &str) -> String {
    let raw = raw.trim();
    let Some(inner) = raw.strip_prefix('{').and_then(|r| r.strip_suffix('}')) else { return unquote(raw).to_string() };
    let name = unquote(snbt_field(inner, &["Name"]).unwrap_or(""));
    let props: Vec<String> = snbt_field(inner, &["Properties"]).map_or(Vec::new(), |p| {
        let p = p.trim().trim_start_matches('{').trim_end_matches('}');
        p.split(',').filter_map(|kv| kv.split_once(':')).map(|(k, v)| format!("{}={}", unquote(k), unquote(v))).collect()
    });
    if props.is_empty() {
        name.to_string()
    } else {
        format!("{name}[{}]", props.join(","))
    }
}

/// Les options d'une tsubu de /particule (ParticleOptions) : `body`, le SNBT entre accolades ; `word`, le bloc ou
/// l'objet de l'ancienne forme. Rien pour les genres simples.
fn particle_arg(kind: u8, body: Option<&str>, word: Option<&str>) -> Result<Option<shared::proto::particle::Arg>, String> {
    use shared::proto::particle::{self as pt, Arg};
    let get = |keys: &[&str]| body.and_then(|b| snbt_field(b, keys));
    let num = |keys: &[&str], d: f64| -> Result<f64, String> { get(keys).map_or(Ok(d), |v| snbt_nums(v).first().copied().ok_or_else(|| format!("Nombre invalide : {v}"))) };
    let mc = pt::MC[kind as usize];
    let size = || -> Result<f32, String> { Ok(num(&["scale", "taille"], 1.0)?.clamp(0.01, 4.0) as f32) };
    Ok(Some(match pt::takes(kind) {
        // La poussiere est rouge si on ne dit rien ; les autres, blanches ; l'effet colore a son opacite.
        pt::COLOR => {
            let def = if mc == "dust" { [255, 0, 0, 255] } else { [255; 4] };
            let c = get(&["color", "couleur"]).map(|v| snbt_color(v, mc == "entity_effect" || mc == "tinted_leaves")).transpose()?.unwrap_or(def);
            Arg::Color(c, size()?)
        }
        pt::FADE => {
            let from = get(&["from_color", "de"]).map(|v| snbt_color(v, false)).transpose()?.unwrap_or([255, 0, 0, 255]);
            let to = get(&["to_color", "vers"]).map(|v| snbt_color(v, false)).transpose()?.unwrap_or(from);
            Arg::Fade(from, to, size()?)
        }
        pt::BLOCK => {
            let raw = get(&["block_state", "bloc"]).or(word).ok_or("Il manque le bloc, par exemple bloc{block_state:\"pierre\"}")?;
            let a = block_arg(&snbt_block(raw))?;
            Arg::Block(a.b, a.m)
        }
        pt::ITEM => {
            let raw = get(&["item", "objet"]).or(word).ok_or("Il manque l'objet, par exemple objet{item:\"pomme\"}")?;
            let raw = match raw.trim().strip_prefix('{').and_then(|r| r.strip_suffix('}')) {
                Some(inner) => snbt_field(inner, &["id"]).unwrap_or(""),
                None => raw,
            };
            let w = unquote(raw);
            Arg::Item(cmd::item_from(w).ok_or_else(|| format!("Objet inconnu : {w}"))?)
        }
        // La vibration file vers le milieu du bloc vise (BlockPositionSource).
        pt::TOWARD => {
            let n = get(&["destination", "but"]).map(snbt_nums).unwrap_or_default();
            if n.len() < 3 {
                return Err("Il manque la destination, par exemple vibration{destination:{type:\"block\",pos:[0,64,0]},arrival_in_ticks:20}".into());
            }
            let p = &n[n.len() - 3..];
            Arg::Toward([p[0] + 0.5, p[1] + 0.5, p[2] + 0.5], (num(&["arrival_in_ticks", "ticks"], 20.0)? / 20.0) as f32, [90, 210, 220, 255])
        }
        pt::TRAIL => {
            let n = get(&["target", "cible"]).map(snbt_nums).unwrap_or_default();
            if n.len() < 3 {
                return Err("Il manque la cible, par exemple trail{target:[0,64,0],color:16711680,duration:20}".into());
            }
            let c = get(&["color", "couleur"]).map(|v| snbt_color(v, false)).transpose()?.unwrap_or([255; 4]);
            Arg::Toward([n[0], n[1], n[2]], (num(&["duration", "duree"], 20.0)? / 20.0) as f32, c)
        }
        pt::DELAY => Arg::Delay((num(&["delay", "attente"], 0.0)? / 20.0) as f32),
        _ => return Ok(None),
    }))
}

impl Server {
    /// Les joueurs designes par un mot : un nom, ou un selecteur (voir `ordres::entities`) dont on garde les joueurs.
    /// Sans mot : qui execute.
    pub(crate) fn targets(&mut self, id: u32, word: Option<&&str>) -> Result<Vec<u32>, String> {
        let list = self.entities(id, word.copied())?;
        let players: Vec<u32> = list.iter().filter_map(|e| if let ordres::Ent::Player(p) = e { Some(*p) } else { None }).collect();
        if players.is_empty() {
            return Err("Cette commande ne vise que des joueurs".into());
        }
        Ok(players)
    }

    /// Des coordonnees de bloc : des nombres, « ~ » (« ~5 ») relatifs a la source, ou « ^ » locales.
    pub(crate) fn coords(&self, id: u32, words: &[&str]) -> Result<[i32; 3], String> {
        let src = self.source(id);
        let mut w: Vec<String> = words.iter().take(3).map(|s| s.to_string()).collect();
        if w.len() < 3 {
            return Err("Il manque une coordonnée".into());
        }
        // Un bloc se donne en nombres entiers, sans le milieu du bloc qu'ajoute une position.
        for x in w.iter_mut() {
            if !x.starts_with('~') && !x.starts_with('^') && !x.contains('.') {
                x.push_str(".0");
            }
        }
        let refs: Vec<&str> = w.iter().map(|s| s.as_str()).collect();
        let p = self.pos3(&src, &refs)?;
        let p = [p[0].floor() as i32, p[1].floor() as i32, p[2].floor() as i32];
        if !self.world.dans_la_hauteur(p[1]) {
            return Err("Hors de la hauteur du monde".into());
        }
        Ok(p)
    }

    fn block_from(word: &str) -> Result<blocks::B, String> {
        // L'air, et l'air des grottes et du vide qui en sont (G17).
        if matches!(cmd::plain(word).trim_start_matches("minecraft:"), "air" | "cave_air" | "air_de_grotte" | "void_air" | "air_du_vide") {
            return Ok(AIR);
        }
        // Un objet qui se pose, ou un bloc par son nom (l'eau, la lave et le petrole, qui ne sont pas des objets).
        let mot = cmd::plain(word);
        let nu = || shared::apport::par_mot_nu(&mot).filter(|b| shared::apport::est_bloc(*b));
        cmd::item_from(word).and_then(items::place_block).or_else(|| shared::props::by_key(&mot)).or_else(nu).ok_or_else(|| format!("Bloc inconnu : {word}"))
    }

    /// /regle [nom] [valeur]
    pub(crate) fn cmd_rule(&mut self, args: &[&str]) -> Result<String, String> {
        let Some(word) = args.first() else {
            let list: Vec<String> = (0..gr::COUNT).map(|i| format!("{}={}", gr::DEFS[i].key, self.game.show(i))).collect();
            return Ok(format!("Règles : {}", list.join(", ")));
        };
        let i = gr::find(word).ok_or_else(|| format!("Règle inconnue : {word}"))?;
        let d = &gr::DEFS[i];
        let Some(v) = args.get(1) else { return Ok(format!("{} = {} ({})", d.key, self.game.show(i), d.help)) };
        if !self.rules.cheats {
            return Err("Changer une règle est réservé aux mondes où la triche est autorisée".into());
        }
        self.game.set(i, v)?;
        self.game_rules_changed();
        Ok(format!("{} = {}", d.key, self.game.show(i)))
    }

    /// Les regles de jeu ont change : on les note dans la sauvegarde, et on applique celles qu'on garde ailleurs.
    pub(crate) fn game_rules_changed(&mut self) {
        if let Some(dir) = &self.save_dir {
            let _ = disque::ecrire(&dir.join("regles_du_jeu.txt"), self.game.to_text().as_bytes());
        }
        // L'ecran F3 de chacun suit la regle `informations_reduites`.
        self.broadcast_all(ServerMsg::DebugInfo { reduced: self.game.on(shared::gamerules::REDUCED_DEBUG_INFO) }, None);
        self.broadcast_all(ServerMsg::ExtPolicy { actions: self.game.on(shared::gamerules::CLIENT_EXTENSION_ACTIONS) }, None);
    }

    /// /titre <joueurs> <texte>
    /// /titre <joueurs> titre|soustitre|barre <texte> ; effacer ; reinitialiser ; delais <apparition> <maintien>
    /// <depart> (en ticks) ; ou /titre <joueurs> <texte> : le titre seul.
    pub(crate) fn cmd_title(&mut self, id: u32, args: &[&str]) -> Result<String, String> {
        use shared::proto::titles as t;
        let who = self.targets(id, args.first())?;
        let rest = &args[1.min(args.len())..];
        let (kind, text, times) = match rest.first().map(|w| cmd::plain(w)).as_deref() {
            Some("titre" | "title") => (t::TITLE, rest[1..].join(" "), [0; 3]),
            Some("soustitre" | "subtitle") => (t::SUBTITLE, rest[1..].join(" "), [0; 3]),
            Some("barre" | "actionbar") => (t::ACTIONBAR, rest[1..].join(" "), [0; 3]),
            Some("effacer" | "clear") => (t::CLEAR, String::new(), [0; 3]),
            Some("reinitialiser" | "reset") => (t::RESET, String::new(), [0; 3]),
            Some("delais" | "times") => {
                let n = |k: usize| rest.get(k).and_then(|w| w.parse::<u16>().ok()).ok_or_else(|| "/titre <joueurs> delais <apparition> <maintien> <depart> (en ticks)".to_string());
                (t::TIMES, String::new(), [n(1)?, n(2)?, n(3)?])
            }
            _ => (t::TITLE, rest.join(" "), [0; 3]),
        };
        if matches!(kind, t::TITLE | t::SUBTITLE | t::ACTIONBAR) && text.is_empty() {
            return Err("Il manque le texte".into());
        }
        // Un composant JSON, comme /title de Minecraft (G12), ou du texte brut.
        let text = self.rich(id, &text);
        for w in &who {
            if let Some(c) = self.clients.get(w) {
                c.send(ServerMsg::Titles { kind, text: text.clone(), times });
            }
        }
        Ok(String::new())
    }

    /// /particule <nom>[{options}] [x y z] [dx dy dz] [vitesse] [nombre] [force|normal] [joueurs] : des tsubu, que
    /// voient les joueurs a 32 blocs (a 512 avec « force »), comme /particle. Tous les genres de Minecraft 26.3, par
    /// notre nom ou le sien ; ceux qui ont des options les prennent en SNBT, comme Minecraft :
    /// poussiere{color:[1,0,0],scale:2}, bloc{block_state:"pierre"} (ou « bloc pierre »), objet{item:"pomme"},
    /// vibration{destination:{type:"block",pos:[x,y,z]},arrival_in_ticks:20}, trail{target:[x,y,z],color:N,duration:N},
    /// shriek{delay:N}.
    pub(crate) fn cmd_particle(&mut self, id: u32, args: &[&str]) -> Result<String, String> {
        use shared::proto::particle as pt;
        let usage = || "/particule <nom>[{options}] [x y z] [dx dy dz] [vitesse] [nombre] [force|normal] [joueurs] ; par exemple flamme, coeur, poussiere{color:[1,0,0],scale:2}, bloc{block_state:\"pierre\"}, objet{item:\"pomme\"}".to_string();
        let word = *args.first().ok_or_else(usage)?;
        let (name, body) = match word.split_once('{') {
            Some((n, b)) => (n, Some(b.strip_suffix('}').ok_or_else(|| format!("Accolade non fermée : {word}"))?)),
            None => (word, None),
        };
        let kind = pt::find(&cmd::plain(name)).ok_or_else(|| format!("Particule inconnue : {name}. {}", usage()))?;
        let mut rest = &args[1..];
        // L'ancienne forme : le bloc ou l'objet en mot suivant (« bloc pierre »).
        let coord = |w: &str| w.starts_with('~') || w.starts_with('^') || w.parse::<f64>().is_ok();
        let mut word_arg = None;
        if body.is_none() && matches!(pt::takes(kind), pt::BLOCK | pt::ITEM) {
            if let Some(w) = rest.first().filter(|w| !coord(w)) {
                word_arg = Some(*w);
                rest = &rest[1..];
            }
        }
        let arg = particle_arg(kind, body, word_arg)?;
        // Ou est la source (un joueur, un bloc de commande, /executer) : la, a hauteur des yeux d'un joueur.
        let src = self.source(id);
        let (here, dim) = (src.pos, src.dim);
        let mut pos = [here[0], here[1] + if self.clients.contains_key(&id) { 1.6 } else { 0.0 }, here[2]];
        if rest.len() >= 3 {
            for k in 0..3 {
                let w = rest[k];
                pos[k] = match w.strip_prefix('~') {
                    Some("") => here[k],
                    Some(d) => here[k] + d.parse::<f64>().map_err(|_| format!("Nombre invalide : {w}"))?,
                    None => w.parse::<f64>().map_err(|_| format!("Nombre invalide : {w}"))?,
                };
            }
        }
        let num = |k: usize, d: f64| -> Result<f64, String> { rest.get(k).map_or(Ok(d), |w| w.parse::<f64>().map_err(|_| format!("Nombre invalide : {w}"))) };
        let delta = [num(3, 0.0)? as f32, num(4, 0.0)? as f32, num(5, 0.0)? as f32];
        let speed = num(6, 0.0)? as f32;
        let count = num(7, 1.0)?.clamp(0.0, 1000.0) as u16;
        let reach = match rest.get(8).map(|w| cmd::plain(w)).as_deref() {
            Some("force") => 512.0,
            Some("normal") | None => 32.0,
            Some(w) => return Err(format!("Mode inconnu : {w} (force ou normal)")),
        };
        // Ceux qui la voient : tous, ou les joueurs nommes (« viewers »).
        let viewers = match rest.get(9) {
            Some(w) => Some(self.targets(id, Some(w))?),
            None => None,
        };
        let mut seen = 0;
        for (cid, c) in self.clients.iter().filter(|(_, c)| c.ready && c.dim == dim) {
            if viewers.as_ref().is_some_and(|v| !v.contains(cid)) {
                continue;
            }
            let d = ((c.pos[0] - pos[0]).powi(2) + (c.pos[1] - pos[1]).powi(2) + (c.pos[2] - pos[2]).powi(2)).sqrt();
            if d <= reach {
                c.send(match arg {
                    Some(arg) => ServerMsg::ParticlesWith { kind, pos, delta, speed, count, arg },
                    None => ServerMsg::Particles { kind, pos, delta, speed, count },
                });
                seen += 1;
            }
        }
        // Comme Minecraft : personne pour la voir, la commande echoue.
        if seen == 0 {
            return Err("La particule n'est visible pour personne".into());
        }
        Ok(format!("Particule « {} » montrée à {seen} joueur(s)", pt::NAMES[kind as usize]))
    }

    /// Le pouls de chacun toutes les cinq secondes, et la liste des joueurs (`Tab`) toutes les deux.
    pub(crate) fn tab_tick(&mut self) {
        if self.tick % 100 == 0 {
            let n = (self.tick / 100) as u32;
            for c in self.clients.values_mut().filter(|c| c.ready) {
                // Un pouls reste sans reponse : on en relance un.
                c.ping_sent = Some((n, Instant::now()));
                c.send(ServerMsg::Ping { n });
            }
        }
        if self.tick % 40 == 0 {
            let mut players: Vec<(String, u8, i32, u8, shared::terre::Terre)> = self.clients.values().filter(|c| c.ready && !c.name.is_empty()).map(|c| (c.name.clone(), c.platform, c.ping_ms, c.mode, c.dim)).collect();
            // Comme le tableau de Minecraft : les spectateurs a la fin, puis par nom.
            players.sort_by(|a, b| (a.3 == shared::rules::SPECTATOR).cmp(&(b.3 == shared::rules::SPECTATOR)).then(a.0.to_lowercase().cmp(&b.0.to_lowercase())));
            for c in self.clients.values().filter(|c| c.ready) {
                c.send(ServerMsg::Tab { players: players.clone() });
            }
        }
    }

    /// /poser x y z bloc[etats] [remplacer|garder|detruire|strict] : comme /setblock, rien ne se fait si le bloc y
    /// est deja, dans le meme etat.
    pub(crate) fn cmd_setblock(&mut self, id: u32, args: &[&str]) -> Result<String, String> {
        let p = self.coords(id, args)?;
        let want = block_arg(args.get(3).ok_or("Il manque le bloc")?)?;
        let mode = args.get(4).map(|w| cmd::plain(w)).unwrap_or_default();
        let dim = self.clients.get(&id).map_or(0, |c| c.dim);
        self.enter(dim);
        self.world.ouvrir(p[0], p[2], (p[1], p[1]));
        let here = self.world.get(p).unwrap_or((AIR, 0));
        match mode.as_str() {
            "garder" | "keep" if here.0 != AIR => return Err("Il y a déjà un bloc".into()),
            "detruire" | "destroy" if here.0 != AIR => self.break_block(p, true),
            _ if here == (want.b, want.m) => return Err("Impossible de poser le bloc : il y est déjà".into()),
            _ => {}
        }
        self.world.set(p, want.b, want.m);
        if self.world.chests.remove(&p).is_some() {
            self.cont_dirty.insert(p);
        }
        Ok(format!("Bloc posé en {} {} {}", p[0], p[1], p[2]))
    }

    /// /remplir x1 y1 z1 x2 y2 z2 bloc[etats] [remplacer [filtre]|creux|contour|garder|detruire|strict] : comme
    /// /fill, ne compte que les blocs qui changent, et echoue si aucun ne change.
    pub(crate) fn cmd_fill(&mut self, id: u32, args: &[&str]) -> Result<String, String> {
        if args.len() < 7 {
            return Err("/remplir x1 y1 z1 x2 y2 z2 bloc[etats] [remplacer [filtre]|creux|contour|garder|detruire|strict]".into());
        }
        let a = self.coords(id, &args[0..3])?;
        let b = self.coords(id, &args[3..6])?;
        let block = block_arg(args[6])?;
        let mode = args.get(7).map(|w| cmd::plain(w)).unwrap_or_default();
        // Remplacer seulement ce qui ressemble au filtre (FillCommand, « replace <filter> »).
        let filter = if matches!(mode.as_str(), "remplacer" | "replace") { args.get(8).map(|w| block_arg(w)).transpose()? } else { None };
        let (lo, hi) = ([a[0].min(b[0]), a[1].min(b[1]), a[2].min(b[2])], [a[0].max(b[0]), a[1].max(b[1]), a[2].max(b[2])]);
        let volume = (hi[0] - lo[0] + 1) as i64 * (hi[1] - lo[1] + 1) as i64 * (hi[2] - lo[2] + 1) as i64;
        let limit = self.game.get(gr::MAX_BLOCK_MODIFICATIONS) as i64;
        if volume > limit {
            return Err(format!("Trop de blocs : {volume} (au plus {limit}, la règle blocs_par_commande)"));
        }
        let dim = self.clients.get(&id).map_or(0, |c| c.dim);
        self.enter(dim);
        let mut n = 0;
        for x in lo[0]..=hi[0] {
            for z in lo[2]..=hi[2] {
                self.world.ouvrir(x, z, (lo[1], hi[1]));
                for y in lo[1]..=hi[1] {
                    let edge = x == lo[0] || x == hi[0] || y == lo[1] || y == hi[1] || z == lo[2] || z == hi[2];
                    let p = [x, y, z];
                    let here = self.world.get(p).unwrap_or((AIR, 0));
                    let put = match mode.as_str() {
                        // Creux : le bord, l'interieur vide ; contour : le bord seulement.
                        "creux" | "hollow" => Some(if edge { (block.b, block.m) } else { (AIR, 0) }),
                        "contour" | "outline" => edge.then_some((block.b, block.m)),
                        "garder" | "keep" => (here.0 == AIR).then_some((block.b, block.m)),
                        "remplacer" | "replace" if filter.is_some_and(|f| !f.matches(here)) => None,
                        "detruire" | "destroy" => {
                            if here.0 != AIR {
                                self.break_block(p, true);
                            }
                            Some((block.b, block.m))
                        }
                        _ => Some((block.b, block.m)),
                    };
                    if let Some((nb, nm)) = put {
                        if here != (nb, nm) {
                            self.world.set(p, nb, nm);
                            if self.world.chests.remove(&p).is_some() {
                                self.cont_dirty.insert(p);
                            }
                            n += 1;
                        }
                    }
                }
            }
        }
        if n == 0 {
            return Err("Aucun bloc rempli".into());
        }
        Ok(format!("{n} blocs remplis"))
    }

    /// /cloner [depuis <dimension>] x1 y1 z1 x2 y2 z2 [vers <dimension>] x y z [remplacer|masque|filtre <bloc>]
    /// [normal|force|deplacer] [strict] : comme /clone, avec le contenu des coffres ; la source et la destination ne
    /// se chevauchent qu'avec « force » ; « deplacer » laisse de l'air a la place de ce qui est copie.
    pub(crate) fn cmd_clone(&mut self, id: u32, args: &[&str]) -> Result<String, String> {
        let usage = "/cloner [depuis <dimension>] x1 y1 z1 x2 y2 z2 [vers <dimension>] x y z [remplacer|masque|filtre <bloc>] [normal|force|deplacer]";
        let dim_of = |w: &[&str]| -> Result<shared::terre::Terre, String> {
            let word = w.get(1).ok_or("Il manque la dimension")?;
            ordres::dim_from(word).ok_or_else(|| format!("Dimension inconnue : {word}"))
        };
        let is = |w: &[&str], a: &str, b: &str| w.first().is_some_and(|x| matches!(cmd::plain(x).as_str(), y if y == a || y == b));
        let mut w = args;
        let mut from = self.clients.get(&id).map_or(0, |c| c.dim);
        if is(w, "depuis", "from") {
            from = dim_of(w)?;
            w = &w[2..];
        }
        if w.len() < 9 {
            return Err(usage.into());
        }
        let a = self.coords(id, &w[0..3])?;
        let b = self.coords(id, &w[3..6])?;
        w = &w[6..];
        let mut into = from;
        if is(w, "vers", "to") {
            into = dim_of(w)?;
            w = &w[2..];
        }
        if w.len() < 3 {
            return Err(usage.into());
        }
        let to = self.coords(id, &w[0..3])?;
        w = &w[3..];
        let (mut masked, mut filter) = (false, None);
        if is(w, "masque", "masked") {
            masked = true;
            w = &w[1..];
        } else if is(w, "filtre", "filtered") {
            filter = Some(block_arg(w.get(1).ok_or("Il manque le filtre")?)?);
            w = &w[2..];
        } else if is(w, "remplacer", "replace") {
            w = &w[1..];
        }
        let (force, moving) = (is(w, "force", "force"), is(w, "deplacer", "move"));
        let (lo, hi) = ([a[0].min(b[0]), a[1].min(b[1]), a[2].min(b[2])], [a[0].max(b[0]), a[1].max(b[1]), a[2].max(b[2])]);
        let size = [hi[0] - lo[0] + 1, hi[1] - lo[1] + 1, hi[2] - lo[2] + 1];
        let volume = size[0] as i64 * size[1] as i64 * size[2] as i64;
        let limit = self.game.get(gr::MAX_BLOCK_MODIFICATIONS) as i64;
        if volume > limit {
            return Err(format!("Trop de blocs : {volume} (au plus {limit})"));
        }
        if from == into && !force && (0..3).all(|k| to[k] <= hi[k] && to[k] + size[k] - 1 >= lo[k]) {
            return Err("La source et la destination se chevauchent (« force » pour passer outre)".into());
        }
        self.enter(from);
        // On copie d'abord, pour que la source et la destination puissent se chevaucher.
        let mut copy = Vec::with_capacity(volume as usize);
        for dx in 0..size[0] {
            for dz in 0..size[2] {
                self.world.ouvrir(lo[0] + dx, lo[2] + dz, (lo[1], hi[1]));
                for dy in 0..size[1] {
                    let p = [lo[0] + dx, lo[1] + dy, lo[2] + dz];
                    let c = self.world.get(p).unwrap_or((AIR, 0));
                    if (masked && c.0 == AIR) || filter.is_some_and(|f: BlockArg| !f.matches(c)) {
                        continue;
                    }
                    copy.push(([dx, dy, dz], c, self.world.chests.get(&p).cloned()));
                }
            }
        }
        if moving {
            for (d, _, chest) in &copy {
                let p = [lo[0] + d[0], lo[1] + d[1], lo[2] + d[2]];
                self.world.set(p, AIR, 0);
                if chest.is_some() {
                    self.world.chests.remove(&p);
                    self.cont_dirty.insert(p);
                }
            }
        }
        self.enter(into);
        let mut n = 0;
        for (d, (b, m), chest) in copy {
            let p = [to[0] + d[0], to[1] + d[1], to[2] + d[2]];
            self.world.ouvrir(p[0], p[2], (p[1], p[1]));
            self.world.set(p, b, m);
            let had = match chest {
                Some(c) => {
                    self.world.chests.insert(p, c);
                    true
                }
                None => self.world.chests.remove(&p).is_some(),
            };
            if had {
                self.cont_dirty.insert(p);
            }
            n += 1;
        }
        if n == 0 {
            return Err("Aucun bloc copié".into());
        }
        Ok(format!("{n} blocs copiés"))
    }

    /// /pointmonde [x y z]
    pub(crate) fn cmd_world_spawn(&mut self, id: u32, args: &[&str]) -> Result<String, String> {
        let src = self.source(id);
        let p = if args.len() >= 3 {
            let c = self.coords(id, args)?;
            [c[0] as f64 + 0.5, c[1] as f64, c[2] as f64 + 0.5]
        } else {
            src.pos
        };
        // Le regard qu'on aura en apparaissant la (SetWorldSpawnCommand, l'angle).
        if let Some(y) = args.get(3) {
            let yaw = y.parse::<f64>().map_err(|_| format!("Angle invalide : {y}"))?;
            let pitch = args.get(4).map(|p| p.parse::<f64>().map_err(|_| format!("Angle invalide : {p}"))).transpose()?.unwrap_or(0.0);
            self.ordres.spawns.world_rot = Some([yaw, pitch.clamp(-90.0, 90.0)]);
            self.save_ordres();
        }
        self.spawn = p;
        Ok(format!("Point d'apparition du monde : {:.0} {:.0} {:.0}", p[0], p[1], p[2]))
    }



}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::blocks::STONE;
    use std::sync::mpsc;

    fn lab() -> Server {
        let mut srv = Server::new(7, None);
        srv.world.ensure((0, 0));
        for dz in 0..16 {
            for dx in 0..16 {
                srv.world.set([dx, 300, dz], STONE, 0);
                for dy in 1..=10 {
                    srv.world.set([dx, 300 + dy, dz], AIR, 0);
                }
            }
        }
        srv.world.updates.clear();
        srv.rules.cheats = true;
        srv
    }

    fn player(srv: &mut Server, id: u32, at: [f64; 3], name: &str) -> mpsc::Receiver<ServerMsg> {
        let (tx, rx) = mpsc::channel();
        let mut cl = Client::new(tx, at);
        cl.ready = true;
        cl.name = name.into();
        srv.clients.insert(id, cl);
        rx
    }

    /// F1 : /titre et ses genres, la liste des joueurs et leur latence, la cause et le score a la mort.
    #[test]
    fn titles_tab_list_and_death_screen() {
        use shared::proto::titles as t;
        let mut srv = lab();
        let a = player(&mut srv, 1, [2.5, 301.0, 2.5], "Aiko");
        let _b = player(&mut srv, 2, [4.5, 301.0, 2.5], "Ren");
        srv.chat(1, "/titre @a soustitre Le pont".into());
        srv.chat(1, "/titre @s delais 5 40 5".into());
        srv.chat(1, "/titre @s Bonjour".into());
        srv.chat(1, "/titre @s barre Bon vent".into());
        let got: Vec<(u8, String, [u16; 3])> = a.try_iter().filter_map(|m| if let ServerMsg::Titles { kind, text, times } = m { Some((kind, text, times)) } else { None }).collect();
        assert_eq!(got, vec![(t::SUBTITLE, "Le pont".into(), [0; 3]), (t::TIMES, String::new(), [5, 40, 5]), (t::TITLE, "Bonjour".into(), [0; 3]), (t::ACTIONBAR, "Bon vent".into(), [0; 3])]);
        // Le pouls, sa reponse, la liste.
        srv.tick = 100;
        srv.tab_tick();
        let n = a.try_iter().find_map(|m| if let ServerMsg::Ping { n } = m { Some(n) } else { None }).expect("un pouls");
        srv.on_msg(1, ClientMsg::Pong { n });
        assert!(srv.clients[&1].ping_ms >= 0);
        srv.tick = 120;
        srv.tab_tick();
        let list = a.try_iter().find_map(|m| if let ServerMsg::Tab { players } = m { Some(players) } else { None }).expect("la liste");
        assert_eq!(list.iter().map(|p| p.0.as_str()).collect::<Vec<_>>(), ["Aiko", "Ren"]);
        assert!(list[0].2 >= 0 && list[1].2 == -1);
        // La mort : la cause et le score.
        srv.clients.get_mut(&1).unwrap().score = 37;
        srv.kill(1);
        let died = a.try_iter().find_map(|m| if let ServerMsg::Died { message, score } = m { Some((message, score)) } else { None }).expect("l'ecran de mort");
        assert_eq!(died.1, 37);
        assert!(died.0.contains("Aiko"));
        assert_eq!(srv.clients[&1].score, 0);
    }

    /// F4 : /particule montre des tsubu aux joueurs a 32 blocs (a 512 avec « force »).
    #[test]
    fn the_particle_command() {
        let mut srv = lab();
        let a = player(&mut srv, 1, [2.5, 301.0, 2.5], "Aiko");
        let b = player(&mut srv, 2, [102.5, 301.0, 2.5], "Ren");
        srv.chat(1, "/particule flamme ~ ~1 ~ 0.2 0.2 0.2 0.01 20".into());
        let got = a.try_iter().find_map(|m| if let ServerMsg::Particles { kind, pos, delta, speed, count } = m { Some((kind, pos, delta, speed, count)) } else { None });
        assert_eq!(got, Some((2, [2.5, 302.0, 2.5], [0.2, 0.2, 0.2], 0.01, 20)));
        assert!(!b.try_iter().any(|m| matches!(m, ServerMsg::Particles { .. })), "trop loin");
        srv.chat(1, "/particule nuage 50 300 0 1 1 1 0 5 force".into());
        assert!(b.try_iter().any(|m| matches!(m, ServerMsg::Particles { kind: 14, count: 5, .. })));
        a.try_iter().for_each(drop);
        srv.chat(1, "/particule licorne".into());
        assert!(!a.try_iter().any(|m| matches!(m, ServerMsg::Particles { .. })));
        // G25 : les 128 genres de Minecraft 26.3, par notre nom ou le sien, et leurs options en SNBT.
        use shared::proto::particle::{self as pt, Arg};
        assert_eq!(pt::MC.iter().filter(|m| !m.is_empty()).count(), 128);
        srv.chat(1, "/particule minecraft:heart ~ ~1 ~".into());
        assert!(a.try_iter().any(|m| matches!(m, ServerMsg::Particles { kind, .. } if pt::NAMES[kind as usize] == "coeur")));
        let with = |srv: &mut Server, line: &str| {
            srv.chat(1, line.into());
            a.try_iter().find_map(|m| if let ServerMsg::ParticlesWith { arg, .. } = m { Some(arg) } else { None })
        };
        assert_eq!(with(&mut srv, "/particule dust{color:[0.0,0.5,1.0],scale:2} ~ ~1 ~"), Some(Arg::Color([0, 128, 255, 255], 2.0)));
        assert_eq!(with(&mut srv, "/particule poussiere"), Some(Arg::Color([255, 0, 0, 255], 1.0)), "rouge sans rien dire");
        assert_eq!(with(&mut srv, "/particule bloc pierre ~ ~1 ~"), Some(Arg::Block(STONE, 0)));
        assert_eq!(with(&mut srv, "/particule block{block_state:{Name:\"pierre\"}} ~ ~1 ~"), Some(Arg::Block(STONE, 0)));
        assert_eq!(with(&mut srv, "/particule vibration{destination:{type:\"block\",pos:[1,302,1]},arrival_in_ticks:40}"), Some(Arg::Toward([1.5, 302.5, 1.5], 2.0, [90, 210, 220, 255])));
        assert_eq!(with(&mut srv, "/particule trail{target:[4,303,4],color:16711680,duration:10}"), Some(Arg::Toward([4.0, 303.0, 4.0], 0.5, [255, 0, 0, 255])));
        assert_eq!(with(&mut srv, "/particule shriek{delay:10}"), Some(Arg::Delay(0.5)));
        assert_eq!(with(&mut srv, "/particule dust_color_transition{from_color:[1,0,0],to_color:[0,0,1],scale:1.5}"), Some(Arg::Fade([255, 0, 0, 255], [0, 0, 255, 255], 1.5)));
        assert!(srv.cmd_particle(1, &["bloc"]).is_err(), "il manque le bloc");
        // Seulement pour Ren, trop loin : personne ne la voit, la commande echoue.
        assert!(srv.cmd_particle(1, &["coeur", "~", "~", "~", "0", "0", "0", "0", "1", "normal", "Ren"]).is_err());
        assert!(srv.cmd_particle(1, &["coeur", "~", "~", "~", "0", "0", "0", "0", "1", "normal", "Aiko"]).is_ok());
    }

    #[test]
    fn selectors_reach_the_right_players() {
        let mut srv = lab();
        let _a = player(&mut srv, 1, [2.5, 301.0, 2.5], "Aiko");
        let _b = player(&mut srv, 2, [4.5, 301.0, 2.5], "Ren");
        let _c = player(&mut srv, 3, [14.5, 301.0, 14.5], "Kai");
        assert_eq!(srv.targets(1, Some(&"@s")).unwrap(), vec![1]);
        assert_eq!(srv.targets(1, Some(&"@a")).unwrap().len(), 3);
        assert_eq!(srv.targets(3, Some(&"@p")).unwrap(), vec![3], "le plus proche de Kai, c'est Kai");
        assert_eq!(srv.targets(1, Some(&"ren")).unwrap(), vec![2]);
        assert!(srv.targets(1, Some(&"Personne")).is_err());
        srv.chat(1, "/donner diamant 2 @a".into());
        for id in [1, 2, 3] {
            assert_eq!(items::count(&srv.clients[&id].inv, items::DIAMOND), 2);
        }
        srv.chat(1, "/tp @a 8 305 8".into());
        // Comme Minecraft, un nombre entier vise le milieu du bloc en x et z.
        assert!([1, 2, 3].iter().all(|id| srv.clients[id].pos == [8.5, 305.0, 8.5]));
    }

    #[test]
    fn fill_set_and_clone_blocks() {
        let mut srv = lab();
        let _a = player(&mut srv, 1, [2.5, 301.0, 2.5], "Aiko");
        srv.chat(1, "/poser 3 302 3 pierre".into());
        assert_eq!(srv.world.get([3, 302, 3]).map(|x| x.0), Some(STONE));
        srv.chat(1, "/poser 3 302 3 planches_de_hinoki garder".into());
        assert_eq!(srv.world.get([3, 302, 3]).map(|x| x.0), Some(STONE), "garder : rien ne change");
        // Un pave creux de 5 x 4 x 5 : les bords pleins, le dedans vide.
        srv.chat(1, "/remplir 5 301 5 9 304 9 pierre creux".into());
        assert_eq!(srv.world.get([5, 301, 5]).map(|x| x.0), Some(STONE));
        assert_eq!(srv.world.get([7, 302, 7]).map(|x| x.0), Some(AIR));
        // On le copie ailleurs, a l'identique.
        srv.chat(1, "/cloner 5 301 5 9 304 9 0 305 0".into());
        assert_eq!(srv.world.get([0, 305, 0]).map(|x| x.0), Some(STONE));
        assert_eq!(srv.world.get([2, 306, 2]).map(|x| x.0), Some(AIR));
        // Trop de blocs pour la regle blocs_par_commande.
        srv.game.0[gr::MAX_BLOCK_MODIFICATIONS] = 10;
        assert!(srv.cmd_fill(1, &["0", "301", "0", "15", "305", "15", "pierre"]).is_err());
    }

    /// G25 : les etats de bloc, le filtre de /remplir, les modes de /cloner, comme /setblock, /fill et /clone.
    #[test]
    fn block_states_filters_and_clone_modes() {
        let mut srv = lab();
        let _a = player(&mut srv, 1, [2.5, 301.0, 2.5], "Aiko");
        let stairs = cmd::item_word(blocks::PLANK_STAIRS as shared::items::Id);
        let door = cmd::item_word(blocks::DOOR as shared::items::Id);
        // Un escalier tourne au nord, a l'envers ; une porte ouverte au sud, charniere a droite, moitie haute.
        srv.cmd_setblock(1, &["3", "302", "3", &format!("{stairs}[sens=nord,moitie=haut]")]).unwrap();
        assert_eq!(srv.world.get([3, 302, 3]), Some((blocks::PLANK_STAIRS, 3 | 4)));
        srv.cmd_setblock(1, &["4", "302", "3", &format!("{door}[facing=south,open=true,hinge=right,half=upper]")]).unwrap();
        assert_eq!(srv.world.get([4, 302, 3]), Some((blocks::DOOR, 2 << blocks::DOOR_FACING | blocks::DOOR_OPEN | blocks::DOOR_HINGE | blocks::DOOR_UPPER)));
        // La meta brute, celle de l'ecran F3 ; un etat qui n'existe pas pour ce bloc est refuse.
        srv.cmd_setblock(1, &["5", "302", "3", "pierre[etat=0]"]).unwrap();
        assert!(srv.cmd_setblock(1, &["6", "302", "3", "pierre[sens=nord]"]).is_err());
        assert!(srv.cmd_setblock(1, &["5", "302", "3", "pierre"]).is_err(), "deja la : rien ne change");
        // /executer si bloc compare les etats donnes seulement.
        let s = "pierre";
        assert!(crate::commandes::block_arg(&format!("{stairs}[sens=nord]")).unwrap().matches((blocks::PLANK_STAIRS, 3 | 4)));
        assert!(!crate::commandes::block_arg(&format!("{stairs}[moitie=bas]")).unwrap().matches((blocks::PLANK_STAIRS, 3 | 4)));
        assert!(crate::commandes::block_arg(s).unwrap().matches((STONE, 9)));
        // /remplir ... remplacer <filtre> : seulement ce qui ressemble au filtre.
        srv.cmd_fill(1, &["0", "303", "0", "3", "303", "0", "pierre"]).unwrap();
        srv.cmd_setblock(1, &["1", "303", "0", &format!("{stairs}[sens=nord]")]).unwrap();
        let r = srv.cmd_fill(1, &["0", "303", "0", "3", "303", "0", &stairs, "remplacer", "pierre"]).unwrap();
        assert_eq!(r, "3 blocs remplis");
        assert_eq!(srv.world.get([1, 303, 0]), Some((blocks::PLANK_STAIRS, 3)), "l'escalier n'est pas de la pierre : il reste tourne au nord");
        assert!(srv.cmd_fill(1, &["0", "303", "0", "3", "303", "0", &stairs, "remplacer", &format!("{stairs}[sens=est]")]).is_err(), "aucun bloc ne change");
        // /cloner : chevauchement refuse sans « force » ; filtre ; deplacer laisse de l'air et emporte les coffres.
        assert!(srv.cmd_clone(1, &["0", "303", "0", "3", "303", "0", "1", "303", "0"]).is_err());
        assert!(srv.cmd_clone(1, &["0", "303", "0", "3", "303", "0", "1", "303", "0", "remplacer", "force"]).is_ok());
        srv.cmd_fill(1, &["0", "304", "5", "3", "304", "5", "pierre"]).unwrap();
        srv.cmd_setblock(1, &["2", "304", "5", &stairs]).unwrap();
        let r = srv.cmd_clone(1, &["0", "304", "5", "3", "304", "5", "0", "306", "5", "filtre", "pierre"]).unwrap();
        assert_eq!(r, "3 blocs copiés");
        assert_eq!(srv.world.get([2, 306, 5]).map(|x| x.0), Some(AIR));
        srv.world.chests.insert([0, 304, 5], vec![Some(items::Stack::new(items::STICK, 5)), None]);
        srv.cmd_clone(1, &["0", "304", "5", "3", "304", "5", "0", "308", "5", "remplacer", "deplacer"]).unwrap();
        assert_eq!(srv.world.get([0, 304, 5]).map(|x| x.0), Some(AIR));
        assert_eq!(srv.world.get([2, 308, 5]).map(|x| x.0), Some(blocks::PLANK_STAIRS));
        assert!(!srv.world.chests.contains_key(&[0, 304, 5]));
        assert_eq!(srv.world.chests.get(&[0, 308, 5]).and_then(|c| c[0]).map(|s| s.n), Some(5));
    }

    #[test]
    fn game_rules_change_the_game() {
        let mut srv = lab();
        let rx = player(&mut srv, 1, [2.5, 301.0, 2.5], "Aiko");
        srv.chat(1, "/regle garder_inventaire vrai".into());
        assert!(srv.game.on(gr::KEEP_INVENTORY));
        srv.clients.get_mut(&1).unwrap().inv[0] = Some(Stack::new(items::DIAMOND, 3));
        srv.clients.get_mut(&1).unwrap().xp = 500;
        srv.kill(1);
        assert_eq!(srv.clients[&1].inv[0].map(|s| s.n), Some(3), "on garde ses objets");
        assert_eq!(srv.clients[&1].xp, 500, "et son experience");
        assert!(srv.drops.is_empty());
        srv.respawn(1);
        // Plus de degats de chute, plus de soleil qui avance.
        srv.chat(1, "/regle degats_de_chute faux".into());
        assert_eq!(srv.hurt(1, 5.0, blessure::Dmg::Fall, Vec3::ZERO, false, 0), Struck::Missed);
        srv.chat(1, "/regle advance_time false".into());
        let t = srv.time;
        srv.tick();
        assert_eq!(srv.time, t);
        // Une regle se lit, et son nom anglais marche aussi ; une valeur hors bornes est refusee.
        srv.chat(1, "/regle keepInventory".into());
        srv.chat(1, "/regle pourcentage_dormeurs 150".into());
        let said: Vec<String> = rx.try_iter().filter_map(|m| if let ServerMsg::Chat { text, .. } = m { Some(text) } else { None }).collect();
        assert!(said.iter().any(|t| t.starts_with("garder_inventaire = vrai")), "{said:?}");
        assert!(said.iter().any(|t| t.contains("de 0 a 101")), "{said:?}");
        // Sans triche, on ne change pas les regles (on les lit).
        srv.rules.cheats = false;
        srv.chat(1, "/regle garder_inventaire faux".into());
        assert!(srv.game.on(gr::KEEP_INVENTORY));
    }

    #[test]
    fn the_scoreboard_counts_and_shows() {
        let mut srv = lab();
        let rx = player(&mut srv, 1, [2.5, 301.0, 2.5], "Aiko");
        let _b = player(&mut srv, 2, [4.5, 301.0, 2.5], "Ren");
        srv.chat(1, "/tableau objectif ajouter kills".into());
        srv.chat(1, "/tableau score ajouter @a kills 2".into());
        srv.chat(1, "/tableau score ajouter Ren kills 3".into());
        srv.chat(1, "/tableau objectif afficher kills".into());
        let side = rx.try_iter().filter_map(|m| if let ServerMsg::Sidebar { title, lines } = m { Some((title, lines)) } else { None }).last().unwrap();
        assert_eq!(side, ("kills".to_string(), vec![("Ren".to_string(), 5), ("Aiko".to_string(), 2)]));
        assert_eq!(Scoreboard::from_text(&srv.scores.to_text()), srv.scores);
    }
}
