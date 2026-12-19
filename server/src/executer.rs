//! G12 : `/executer`, la commande /execute de Minecraft 26.3 (ExecuteCommand). Elle change la source d'une commande
//! (qui, ou, tourne comment, dans quel monde), la soumet a des conditions, garde son resultat, puis la lance :
//! - `as` / `en_tant_que <cibles>` : chacune execute ;
//! - `at` / `a <cibles>` : a la place, au regard et dans le monde de chacune ;
//! - `positioned` / `positionne <x y z>` ou `positionne as <cibles>` ;
//! - `rotated` / `tourne <lacet> <tangage>` ou `tourne as <cibles>` ;
//! - `facing` / `face <x y z>` ou `face entity <cibles> eyes|feet` ;
//! - `align` / `aligne <axes>` ; `anchored` / `ancre eyes|feet` ; `in` / `dans <monde>` ;
//! - `if` / `si` et `unless` / `sauf` : `block`, `blocks ... all|masked`, `entity`, `score ... <op> ...` ou
//!   `score ... matches <borne>`, `dimension`, `loaded` ;
//! - `store` / `stocker result|success score <cibles> <objectif>` ;
//! - `run` / `lancer <commande>`.
//!
//! Les regles `embranchements_max` (MAX_COMMAND_FORKS) et `longueur_max_commandes` (MAX_COMMAND_SEQUENCE_LENGTH)
//! bornent le nombre de sources et de commandes lancees.
use super::*;
use crate::ordres::{look_at, Ent, Source};
use shared::commands as cmd;
use shared::gamerules as gr;

/// Ou garder ce que rend la commande.
#[derive(Clone, Debug)]
struct Store {
    /// Le resultat (sinon : la reussite, 0 ou 1).
    result: bool,
    to: StoreTo,
}

#[derive(Clone, Debug)]
enum StoreTo {
    Score { holders: Vec<String>, objective: String },
    /// Des donnees (stockage, entite, bloc) : le chemin, l'echelle, et si le nombre est entier.
    Data { target: crate::donnees::Target, path: String, scale: f64, int: bool },
    /// Une barre de `/barre` : sa valeur, ou son maximum.
    Bar { key: String, max: bool },
}

impl Server {
    /// Lance une fonction avec cette source imposee, puis remet l'ancienne.
    pub(crate) fn with_src<T>(&mut self, s: &Source, f: impl FnOnce(&mut Self) -> T) -> T {
        let saved = self.ordres.src.replace(s.clone());
        let out = f(self);
        self.ordres.src = saved;
        out
    }

    /// /executer ...
    pub(crate) fn cmd_execute(&mut self, id: u32, name: &str, args: &[&str]) -> Result<String, String> {
        let usage = "/executer [as|at|positionne|tourne|face|aligne|ancre|dans|si|sauf|stocker ...] lancer <commande>";
        let forks = self.game.get(gr::MAX_COMMAND_FORKS).max(1) as usize;
        let mut ctxs: Vec<(Source, Vec<Store>)> = vec![(self.source(id), Vec::new())];
        let mut i = 0;
        let word = |k: usize| -> Result<&str, String> { args.get(k).copied().ok_or_else(|| usage.to_string()) };
        while i < args.len() {
            let sub = cmd::plain(args[i]);
            i += 1;
            match sub.as_str() {
                "as" | "en_tant_que" => {
                    let w = word(i)?;
                    i += 1;
                    let mut next = Vec::new();
                    for (s, st) in &ctxs {
                        for e in self.with_src(s, |srv| srv.entities(id, Some(w))).unwrap_or_default() {
                            next.push((Source { who: Some(e), ..s.clone() }, st.clone()));
                        }
                    }
                    ctxs = next;
                }
                "at" | "a" => {
                    let w = word(i)?;
                    i += 1;
                    let mut next = Vec::new();
                    for (s, st) in &ctxs {
                        for e in self.with_src(s, |srv| srv.entities(id, Some(w))).unwrap_or_default() {
                            let Some(pos) = self.ent_pos(e) else { continue };
                            next.push((Source { pos, rot: self.ent_rot(e), dim: self.ent_dim(e), ..s.clone() }, st.clone()));
                        }
                    }
                    ctxs = next;
                }
                "positioned" | "positionne" => {
                    if matches!(cmd::plain(word(i)?).as_str(), "as" | "en_tant_que") {
                        let w = word(i + 1)?;
                        i += 2;
                        let mut next = Vec::new();
                        for (s, st) in &ctxs {
                            for e in self.with_src(s, |srv| srv.entities(id, Some(w))).unwrap_or_default() {
                                let Some(pos) = self.ent_pos(e) else { continue };
                                next.push((Source { pos, ..s.clone() }, st.clone()));
                            }
                        }
                        ctxs = next;
                    } else {
                        let w = [word(i)?, word(i + 1)?, word(i + 2)?];
                        i += 3;
                        for (s, _) in ctxs.iter_mut() {
                            s.pos = self.pos3(s, &w)?;
                        }
                    }
                }
                "rotated" | "tourne" => {
                    if matches!(cmd::plain(word(i)?).as_str(), "as" | "en_tant_que") {
                        let w = word(i + 1)?;
                        i += 2;
                        let mut next = Vec::new();
                        for (s, st) in &ctxs {
                            for e in self.with_src(s, |srv| srv.entities(id, Some(w))).unwrap_or_default() {
                                next.push((Source { rot: self.ent_rot(e), ..s.clone() }, st.clone()));
                            }
                        }
                        ctxs = next;
                    } else {
                        let (a, b) = (word(i)?, word(i + 1)?);
                        i += 2;
                        for (s, _) in ctxs.iter_mut() {
                            s.rot = rotation(s.rot, a, b)?;
                        }
                    }
                }
                "facing" | "face" => {
                    if matches!(cmd::plain(word(i)?).as_str(), "entity" | "entite") {
                        let (w, anchor) = (word(i + 1)?, cmd::plain(word(i + 2)?));
                        i += 3;
                        let mut next = Vec::new();
                        for (s, st) in &ctxs {
                            for e in self.with_src(s, |srv| srv.entities(id, Some(w))).unwrap_or_default() {
                                let Some(p) = self.ent_pos(e) else { continue };
                                let lift = if matches!(anchor.as_str(), "eyes" | "yeux") { self.ent_eye(e) } else { 0.0 };
                                let rot = look_at(self.anchor_point(s), Vec3::from(p) + Vec3::Y * lift);
                                next.push((Source { rot, ..s.clone() }, st.clone()));
                            }
                        }
                        ctxs = next;
                    } else {
                        let w = [word(i)?, word(i + 1)?, word(i + 2)?];
                        i += 3;
                        for (s, _) in ctxs.iter_mut() {
                            let to = Vec3::from(self.pos3(s, &w)?);
                            s.rot = look_at(self.anchor_point(s), to);
                        }
                    }
                }
                "align" | "aligne" => {
                    let axes = word(i)?.to_string();
                    i += 1;
                    if axes.is_empty() || !axes.chars().all(|c| "xyz".contains(c)) {
                        return Err(format!("Axes invalides : {axes} (x, y, z, xz...)"));
                    }
                    for (s, _) in ctxs.iter_mut() {
                        for (k, a) in ['x', 'y', 'z'].iter().enumerate() {
                            if axes.contains(*a) {
                                s.pos[k] = s.pos[k].floor();
                            }
                        }
                    }
                }
                "anchored" | "ancre" => {
                    let eyes = matches!(cmd::plain(word(i)?).as_str(), "eyes" | "yeux");
                    i += 1;
                    for (s, _) in ctxs.iter_mut() {
                        s.eyes = eyes;
                    }
                }
                // Une creature invoquee la ou l'on est devient la source.
                "summon" | "invoquer" => {
                    let w = word(i)?;
                    i += 1;
                    let kind = cmd::mob_from(shared::selecteur::bare(w)).ok_or_else(|| format!("Créature inconnue : {w}"))?;
                    let mut next = Vec::new();
                    for (s, st) in &ctxs {
                        if self.dim != s.dim {
                            self.enter(s.dim);
                        }
                        let mob = self.next_drop;
                        self.spawn_mob(kind, Vec3::from(s.pos), crate::ordres::from_mc(s.rot).0, shared::mobs::max_hp(kind));
                        if self.mobs.iter().any(|m| m.id == mob) {
                            next.push((Source { who: Some(Ent::Mob(mob)), ..s.clone() }, st.clone()));
                        }
                    }
                    ctxs = next;
                }
                // Les entites liees a la source : sa monture, ses passagers, celui qui la conduit, sa cible, son
                // dernier agresseur.
                "on" | "lie" => {
                    let w = cmd::plain(word(i)?);
                    i += 1;
                    let mut next = Vec::new();
                    for (s, st) in &ctxs {
                        let Some(me) = s.who else { continue };
                        let mob = |srv: &Server, m: u32| srv.mobs.iter().find(|x| x.id == m).map(|x| (x.seat, x.ride.seats.clone(), x.target, x.slayer));
                        let found: Vec<Ent> = match (w.as_str(), me) {
                            ("vehicle" | "monture", Ent::Player(p)) => self.clients.get(&p).and_then(|c| c.riding).map(Ent::Mob).into_iter().collect(),
                            ("vehicle" | "monture", Ent::Mob(m)) => mob(self, m).and_then(|x| x.0).map(Ent::Mob).into_iter().collect(),
                            ("passengers" | "passagers", Ent::Mob(m)) => mob(self, m).map_or(Vec::new(), |x| x.1.iter().map(|s| match s {
                                crate::bateau::Seat::Player(p) => Ent::Player(*p),
                                crate::bateau::Seat::Mob(o) => Ent::Mob(*o),
                            }).collect()),
                            ("controller" | "conducteur", Ent::Mob(m)) => mob(self, m).and_then(|x| x.1.first().copied()).map(|s| match s {
                                crate::bateau::Seat::Player(p) => Ent::Player(p),
                                crate::bateau::Seat::Mob(o) => Ent::Mob(o),
                            }).into_iter().collect(),
                            ("target" | "cible", Ent::Mob(m)) => mob(self, m).and_then(|x| x.2).map(Ent::Player).into_iter().collect(),
                            ("attacker" | "agresseur", Ent::Mob(m)) => mob(self, m).and_then(|x| x.3).map(|x| Ent::Player(x.0)).into_iter().collect(),
                            ("vehicle" | "monture" | "passengers" | "passagers" | "controller" | "conducteur" | "target" | "cible" | "attacker" | "agresseur", _) => Vec::new(),
                            _ => return Err(format!("Lien inconnu : {w} (vehicle, passengers, controller, target, attacker)")),
                        };
                        for e in found {
                            next.push((Source { who: Some(e), ..s.clone() }, st.clone()));
                        }
                    }
                    ctxs = next;
                }
                "in" | "dans" => {
                    let w = word(i)?;
                    i += 1;
                    let dim = crate::ordres::dim_from(w).ok_or_else(|| format!("Monde inconnu : {w} (surface, yomi, takama, {})", shared::terre::NATIONS.iter().map(|n| n.mot).collect::<Vec<_>>().join(", ")))?;
                    for (s, _) in ctxs.iter_mut() {
                        s.dim = dim;
                    }
                }
                "if" | "si" | "unless" | "sauf" => {
                    let want = matches!(sub.as_str(), "if" | "si");
                    let (used, last) = self.test_len(args, i)?;
                    let cond: Vec<&str> = args[i..i + used].to_vec();
                    i += used;
                    let mut count = 0i64;
                    let mut next = Vec::new();
                    for (s, st) in ctxs {
                        let n = self.with_src(&s, |srv| srv.test(id, &cond))?;
                        if (n > 0) == want {
                            count += if want { n } else { 1 };
                            next.push((s, st));
                        }
                    }
                    ctxs = next;
                    // Une condition au bout de la commande : elle dit si elle tient (et combien de fois).
                    if last {
                        if ctxs.is_empty() {
                            return Err("Test échoué".into());
                        }
                        self.ordres.value = Some(count as i32);
                        return Ok(format!("Test réussi : {count}"));
                    }
                }
                "store" | "stocker" => {
                    let kind = cmd::plain(word(i)?);
                    let result = match kind.as_str() {
                        "result" | "resultat" => true,
                        "success" | "reussite" => false,
                        _ => return Err("/executer stocker result|success score <cibles> <objectif>".into()),
                    };
                    let what = cmd::plain(word(i + 1)?);
                    // Des donnees : stockage <nom>, entite <cible> ou bloc <x y z>, puis chemin, genre, echelle.
                    if matches!(what.as_str(), "storage" | "stockage" | "entity" | "entite" | "block" | "bloc") {
                        let span = if matches!(what.as_str(), "block" | "bloc") { 4 } else { 2 };
                        let path = word(i + 1 + span)?.to_string();
                        let int = !matches!(cmd::plain(word(i + 2 + span)?).as_str(), "float" | "double");
                        let scale: f64 = word(i + 3 + span)?.parse().map_err(|_| "Échelle invalide".to_string())?;
                        for (s, st) in ctxs.iter_mut() {
                            let target = self.with_src(s, |srv| srv.data_target(id, &args[i + 1..i + 1 + span]))?.0;
                            st.push(Store { result, to: StoreTo::Data { target, path: path.clone(), scale, int } });
                        }
                        i += 4 + span;
                        continue;
                    }
                    let (w, obj) = (word(i + 2)?, word(i + 3)?.to_string());
                    i += 4;
                    match what.as_str() {
                        "score" => {
                            if !self.scores.objectives.contains_key(&obj) {
                                return Err(format!("Objectif inconnu : {obj}"));
                            }
                            for (s, st) in ctxs.iter_mut() {
                                let holders = self.holders(id, s, w)?;
                                st.push(Store { result, to: StoreTo::Score { holders, objective: obj.clone() } });
                            }
                        }
                        "bossbar" | "barre" => {
                            if !self.ordres.bars.contains_key(w) {
                                return Err(format!("Pas de barre {w}"));
                            }
                            let max = matches!(cmd::plain(&obj).as_str(), "max");
                            for (_, st) in ctxs.iter_mut() {
                                st.push(Store { result, to: StoreTo::Bar { key: w.to_string(), max } });
                            }
                        }
                        _ => return Err(format!("On stocke dans un score ou une barre : {what}")),
                    }
                }
                "run" | "lancer" => {
                    let line = args[i..].join(" ");
                    if line.is_empty() {
                        return Err("Il manque la commande à lancer".into());
                    }
                    return self.run_all(id, name, &line, ctxs);
                }
                other => return Err(format!("Sous-commande inconnue : {other}. {usage}")),
            }
            if ctxs.len() > forks {
                return Err(format!("Trop de sources : {} (au plus {forks}, la règle embranchements_max)", ctxs.len()));
            }
            if ctxs.is_empty() {
                // Plus personne : rien ne se lance (Minecraft ne dit rien de plus).
                self.ordres.value = Some(0);
                return Err("Aucune source ne reste".into());
            }
        }
        Err(usage.into())
    }

    /// Le point d'ou part le regard : la position, ou les yeux de qui execute avec `ancre eyes`.
    fn anchor_point(&self, s: &Source) -> Vec3 {
        let lift = if s.eyes { s.who.map_or(0.0, |e| self.ent_eye(e)) } else { 0.0 };
        Vec3::from(s.pos) + Vec3::Y * lift
    }

    /// Les noms sous lesquels des cibles tiennent leurs scores (`*` : tous ceux qui en ont).
    pub(crate) fn holders(&mut self, id: u32, s: &Source, w: &str) -> Result<Vec<String>, String> {
        if w.starts_with('@') {
            let list = self.with_src(s, |srv| srv.entities(id, Some(w)))?;
            return Ok(list.into_iter().map(|e| self.holder(e)).collect());
        }
        if w == "*" {
            let mut all: Vec<String> = self.scores.objectives.values().flat_map(|m| m.keys().cloned()).collect();
            all.sort();
            all.dedup();
            return Ok(all);
        }
        Ok(vec![w.to_string()])
    }

    /// Combien de mots prend une condition, et si elle finit la commande.
    fn test_len(&self, args: &[&str], i: usize) -> Result<(usize, bool), String> {
        let kind = cmd::plain(args.get(i).ok_or("Il manque la condition")?);
        let n = match kind.as_str() {
            "block" | "bloc" => 5,
            "blocks" | "blocs" => 11,
            "entity" | "entite" | "dimension" | "monde" => 2,
            "loaded" | "charge" => 4,
            "score" => match args.get(i + 3).map(|w| cmd::plain(w)).as_deref() {
                Some("matches" | "dans") => 5,
                _ => 6,
            },
            "biome" | "pays" => 5,
            "data" | "donnees" => match args.get(i + 1).map(|w| cmd::plain(w)).as_deref() {
                Some("block" | "bloc") => 6,
                _ => 4,
            },
            "items" | "objets" => match args.get(i + 1).map(|w| cmd::plain(w)).as_deref() {
                Some("block" | "bloc") => 7,
                _ => 5,
            },
            other => return Err(format!("Condition inconnue : {other} (block, blocks, entity, score, dimension, loaded, biome, data, items)")),
        };
        if i + n > args.len() {
            return Err(format!("Condition incomplète : {kind}"));
        }
        Ok((n, i + n == args.len()))
    }

    /// Une condition, pour la source en cours : combien de fois elle tient (0 : elle ne tient pas).
    fn test(&mut self, id: u32, w: &[&str]) -> Result<i64, String> {
        let src = self.source(id);
        match cmd::plain(w[0]).as_str() {
            "block" | "bloc" => {
                // G17 : l'air du vide hors du monde, l'air des grottes sous un toit (cave_air, void_air).
                let word = cmd::plain(w[4]);
                let word = word.trim_start_matches("minecraft:");
                let void = matches!(word, "void_air" | "air_du_vide");
                let p = match self.coords(id, &w[1..4]) {
                    Ok(p) => Some(p),
                    Err(_) if void => None,
                    Err(e) => return Err(e),
                };
                if self.dim != src.dim {
                    self.enter(src.dim);
                }
                let here = p.and_then(|p| self.world.get(p));
                let moving = p.and_then(|p| self.world.moving.get(&p)).is_some_and(|t| *t >= self.tick);
                Ok(match word {
                    _ if void => here.is_none(),
                    // G18 : la case ou glisse un bloc pousse (moving_piston).
                    _ if shared::kaseki::MOVING_WORDS.contains(&word) => moving,
                    "cave_air" | "air_de_grotte" => here.is_some_and(|x| x.0 == AIR) && p.is_some_and(|p| self.sky_straight(p) < 15),
                    _ => {
                        let want = crate::commandes::block_arg(w[4])?;
                        want.matches(here.unwrap_or((AIR, 0)))
                    }
                } as i64)
            }
            "blocks" | "blocs" => {
                let (a, b, d) = (self.coords(id, &w[1..4])?, self.coords(id, &w[4..7])?, self.coords(id, &w[7..10])?);
                let masked = matches!(cmd::plain(w[10]).as_str(), "masked" | "masque");
                if self.dim != src.dim {
                    self.enter(src.dim);
                }
                let lo = [a[0].min(b[0]), a[1].min(b[1]), a[2].min(b[2])];
                let hi = [a[0].max(b[0]), a[1].max(b[1]), a[2].max(b[2])];
                let volume = (hi[0] - lo[0] + 1) as i64 * (hi[1] - lo[1] + 1) as i64 * (hi[2] - lo[2] + 1) as i64;
                if volume > 32768 {
                    return Err(format!("Trop de blocs à comparer : {volume} (au plus 32768)"));
                }
                let mut same = 0;
                for x in lo[0]..=hi[0] {
                    for y in lo[1]..=hi[1] {
                        for z in lo[2]..=hi[2] {
                            let here = self.world.get([x, y, z]).unwrap_or((AIR, 0));
                            let there = self.world.get([d[0] + x - lo[0], d[1] + y - lo[1], d[2] + z - lo[2]]).unwrap_or((AIR, 0));
                            if masked && here.0 == AIR {
                                continue;
                            }
                            if here != there {
                                return Ok(0);
                            }
                            same += 1;
                        }
                    }
                }
                Ok(same.max(1))
            }
            "entity" | "entite" => Ok(self.entities(id, Some(w[1])).map_or(0, |l| l.len() as i64)),
            "dimension" | "monde" => Ok((crate::ordres::dim_from(w[1]).ok_or_else(|| format!("Monde inconnu : {}", w[1]))? == src.dim) as i64),
            "loaded" | "charge" => {
                let p = self.coords(id, &w[1..4])?;
                if self.dim != src.dim {
                    self.enter(src.dim);
                }
                Ok(self.world.chunks.contains_key(&(p[0] >> 4, p[2] >> 4)) as i64)
            }
            "score" => {
                let mine = self.holders(id, &src, w[1])?;
                let obj = w[2];
                let table = self.scores.objectives.get(obj).ok_or_else(|| format!("Objectif inconnu : {obj}"))?.clone();
                let Some(a) = mine.first().and_then(|h| table.get(h)).copied() else { return Ok(0) };
                if matches!(cmd::plain(w[3]).as_str(), "matches" | "dans") {
                    return Ok(shared::selecteur::Range::parse(w[4])?.contains(a as f64) as i64);
                }
                let other = self.holders(id, &src, w[4])?;
                let t2 = self.scores.objectives.get(w[5]).ok_or_else(|| format!("Objectif inconnu : {}", w[5]))?;
                let Some(b) = other.first().and_then(|h| t2.get(h)).copied() else { return Ok(0) };
                let ok = match w[3] {
                    "<" => a < b,
                    "<=" => a <= b,
                    "=" => a == b,
                    ">=" => a >= b,
                    ">" => a > b,
                    op => return Err(format!("Comparaison inconnue : {op} (<, <=, =, >=, >)")),
                };
                Ok(ok as i64)
            }
            "biome" | "pays" => {
                let p = self.coords(id, &w[1..4])?;
                let seed = self.world.graine();
                let want = crate::outils::snake(&cmd::plain(shared::selecteur::bare(w[4])));
                let here = match src.dim {
                    d if d != shared::terre::YOMI && !shared::terre::vide(d) => {
                        let p2 = shared::gen::pays_at(seed, p[0], p[2]);
                        return Ok((crate::outils::pays_from(w[4]).ok_or_else(|| format!("Pays inconnu : {}", w[4]))? == p2) as i64);
                    }
                    shared::terre::YOMI => format!("{:?}", shared::gen::yomi_biome(seed, p[0], p[2])),
                    _ => format!("{:?}", shared::takama::biome(seed, p[0], p[2])),
                };
                Ok((crate::outils::snake(&here) == want) as i64)
            }
            "data" | "donnees" => {
                let span = w.len() - 2;
                let (t, _) = self.data_target(id, &w[1..1 + span])?;
                let v = self.data_read(&t)?;
                let path = shared::snbt::path(w[w.len() - 1])?;
                Ok(shared::snbt::get(&v, &path).is_some() as i64)
            }
            "items" | "objets" => {
                let span = w.len() - 3;
                let (t, _) = self.data_target(id, &w[1..1 + span])?;
                self.items_in(&t, w[w.len() - 2], w[w.len() - 1])
            }
            _ => Ok(0),
        }
    }

    /// Lance la commande pour chaque source, et garde ce qu'elle rend.
    fn run_all(&mut self, id: u32, name: &str, line: &str, ctxs: Vec<(Source, Vec<Store>)>) -> Result<String, String> {
        let limit = self.game.get(gr::MAX_COMMAND_SEQUENCE).max(1) as usize;
        if ctxs.len() > limit {
            return Err(format!("Trop de commandes : {} (au plus {limit}, la règle longueur_max_commandes)", ctxs.len()));
        }
        let mut replies = Vec::new();
        let mut last_err = None;
        let mut total = 0i32;
        for (s, stores) in ctxs {
            self.ordres.value = None;
            let out = self.with_src(&s, |srv| srv.command(id, name, line));
            let (result, success) = match &out {
                Ok(_) => (self.ordres.value.unwrap_or(1), 1),
                Err(_) => (0, 0),
            };
            total += result;
            for st in stores {
                let v = if st.result { result } else { success };
                match st.to {
                    StoreTo::Score { holders, objective } => {
                        if let Some(table) = self.scores.objectives.get_mut(&objective) {
                            for h in holders {
                                table.insert(h, v);
                            }
                        }
                        self.scores_changed();
                    }
                    StoreTo::Bar { key, max } => self.store_bar(&key, max, v),
                    StoreTo::Data { target, path, scale, int } => {
                        let _ = self.data_store(&target, &path, v as f64 * scale, int);
                    }
                }
            }
            match out {
                Ok(r) if !r.is_empty() => replies.push(r),
                Ok(_) => {}
                Err(e) => last_err = Some(e),
            }
        }
        self.ordres.value = Some(total);
        match (replies.is_empty(), last_err) {
            (true, Some(e)) => Err(e),
            _ => Ok(replies.join(" ; ")),
        }
    }
}

/// Un regard de commande : des degres, ou `~` relatif au regard actuel (lacet puis tangage, borne a ±90).
pub fn rotation(now: [f64; 2], yaw: &str, pitch: &str) -> Result<[f64; 2], String> {
    let one = |w: &str, base: f64| -> Result<f64, String> {
        match w.strip_prefix('~') {
            Some("") => Ok(base),
            Some(d) => d.parse::<f64>().map(|v| base + v).map_err(|_| format!("Angle invalide : {w}")),
            None => w.parse::<f64>().map_err(|_| format!("Angle invalide : {w}")),
        }
    };
    Ok([shared::selecteur::wrap_deg(one(yaw, now[0])?), one(pitch, now[1])?.clamp(-90.0, 90.0)])
}
