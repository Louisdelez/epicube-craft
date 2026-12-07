//! G98 : `/epreuve`, la commande `/test` de Minecraft 26.3 (TestCommand, TestFinder, StructureGridSpawner,
//! GameTestRunner, RetryOptions, MultipleTestTracker, FailedTestTracker), sur les shiken et les kensa (D17e).
//!
//! Les epreuves connues sont les modeles gardes (hinagata) : en memoire, et dans `hinagata/` a cote du monde ; un nom
//! sans espace de noms est pris dans `epicube:`, et `*` ou `?` en choisissent plusieurs (ResourceSelectorArgument).
//! Les epreuves lancees par leur nom se posent en grille a trois blocs devant le joueur, au niveau du sol (huit par
//! rangee, cinq blocs entre deux colonnes, six entre deux rangees), par lots de cinquante ; celles des shiken deja
//! poses se lancent sur place. Chacune peut se rejouer (`fois`, `jusqu_a_l_echec`) ; a la fin, le bilan : combien ont
//! tourne, combien de requises ou de facultatives ont echoue.
use super::*;
use shared::hinagata as hg;
use shared::kensa::{self as ks, Trial};
use shared::proto::chat;
use std::collections::VecDeque;

/// L'environnement des epreuves (TestEnvironmentDefinition) : il n'y en a qu'un.
pub const ENVIRONMENT: &str = "epicube:defaut";
/// Les rayons de recherche (TestFinder) : la plus proche, celles d'alentour, celle que l'on regarde.
pub const NEAREST: i32 = 15;
pub const AROUND: i32 = 250;
/// `effacer_tout` : 250 blocs, ou le rayon donne, de 0 a 1024.
pub const CLEAR_MAX: i32 = 1024;
/// La grille (StructureGridSpawner) : huit par rangee, cinq blocs entre colonnes, six entre rangees.
pub const PER_ROW: usize = 8;
pub const COLUMN_GAP: i32 = 5;
pub const ROW_GAP: i32 = 6;
/// Un lot (GameTestBatchFactory.MAX_TESTS_PER_BATCH) ; `verifier` : cent copies par rotation, dix par rangee.
pub const BATCH: usize = 50;
pub const VERIFY_COPIES: usize = 100;
pub const VERIFY_PER_ROW: usize = 10;
/// `creer` : cinq blocs de cote au depart, 48 au plus.
pub const CREATE_SIZE: i32 = 5;
pub const CREATE_MAX: i32 = 48;
/// `pos` : ce que l'on regarde, a dix blocs.
pub const PICK: f64 = 10.0;

/// Combien de fois rejouer une epreuve (RetryOptions) : `tries` 0 = sans fin ; `halt` : s'arreter au premier echec.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Retry {
    pub tries: u32,
    pub halt: bool,
}

impl Retry {
    pub const ONCE: Retry = Retry { tries: 1, halt: true };

    /// RetryOptions.hasTriesLeft.
    pub fn more(&self, attempts: u32, successes: u32) -> bool {
        let failed = attempts != successes;
        (self.tries < 1 || attempts < self.tries) && (!failed || !self.halt)
    }
}

/// Une epreuve a lancer : un shiken deja pose, ou une epreuve connue a poser (son nom complet et sa rotation).
#[derive(Clone, Debug, PartialEq)]
pub enum Job {
    At([i32; 3]),
    New(String, u8),
}

/// Une epreuve qui tourne dans une serie : son shiken, ses essais, ses reussites, requise ou non.
#[derive(Clone, Debug)]
pub struct Track {
    pub pos: [i32; 3],
    pub model: String,
    pub attempts: u32,
    pub successes: u32,
    pub required: bool,
}

/// Une serie lancee par la commande : ses lots, la grille, le compte.
pub struct Series {
    pub source: u32,
    pub batches: VecDeque<Vec<Job>>,
    pub batch_no: usize,
    pub active: Vec<Track>,
    pub rerun: Vec<[i32; 3]>,
    pub retry: Retry,
    pub halt_on_error: bool,
    pub clear_between: bool,
    pub last: Vec<([i32; 3], ([i32; 3], [i32; 3]))>,
    pub first: [i32; 3],
    pub next: [i32; 3],
    pub row_z: i32,
    pub in_row: usize,
    pub per_row: usize,
    pub total: u32,
    pub failed_required: u32,
    pub failed_optional: u32,
}

/// FilenameUtils.wildcardMatch : `*` (tout, meme rien) et `?` (un caractere), en tenant compte de la casse.
pub fn wildcard(text: &str, pattern: &str) -> bool {
    let (t, p): (Vec<char>, Vec<char>) = (text.chars().collect(), pattern.chars().collect());
    let (mut i, mut j, mut star, mut mark) = (0, 0, None, 0);
    while i < t.len() {
        if j < p.len() && (p[j] == '?' || p[j] == t[i]) {
            i += 1;
            j += 1;
        } else if j < p.len() && p[j] == '*' {
            star = Some(j);
            mark = i;
            j += 1;
        } else if let Some(s) = star {
            j = s + 1;
            mark += 1;
            i = mark;
        } else {
            return false;
        }
    }
    while j < p.len() && p[j] == '*' {
        j += 1;
    }
    j == p.len()
}

/// Le nom d'une epreuve choisie : avec son espace de noms (`epicube:` s'il manque).
pub fn selector(word: &str) -> String {
    hg::full_name(word)
}

/// La rotation de `n` quarts de tour (StructureUtils.getRotationForRotationSteps).
pub fn rotation_steps(n: i32) -> u8 {
    n.rem_euclid(4) as u8
}

/// Ou l'on se met pour regarder une epreuve (TestCommand.locate) : trois blocs devant son shiken, vers lui ; et le
/// regard (degres de Minecraft).
pub fn viewpoint(pos: [i32; 3], rotation: u8) -> ([i32; 3], i32) {
    // Le nord tourne avec l'epreuve : nord, est, sud, ouest.
    let (dx, dz) = [(0, -1), (1, 0), (0, 1), (-1, 0)][(rotation & 3) as usize];
    // Le regard vers l'oppose : sud 0, ouest 90, nord 180, est -90.
    let yaw = [0, 90, 180, -90][(rotation & 3) as usize];
    ([pos[0] + 3 * dx, pos[1], pos[2] + 3 * dz], yaw)
}

impl Server {
    /// Les epreuves connues : les modeles gardes, en memoire puis sur le disque.
    pub(crate) fn test_ids(&self) -> Vec<String> {
        let mut out: Vec<String> = self.hinagata.keys().cloned().collect();
        if let Some(dir) = self.world.dir.as_ref().map(|d| d.join("hinagata")) {
            let mut stack = vec![(dir.clone(), String::new(), String::new())];
            while let Some((d, ns, path)) = stack.pop() {
                let Ok(rd) = std::fs::read_dir(&d) else { continue };
                for e in rd.flatten() {
                    let name = e.file_name().to_string_lossy().into_owned();
                    if e.path().is_dir() {
                        let (n, p) = if ns.is_empty() { (name.clone(), String::new()) } else { (ns.clone(), if path.is_empty() { name.clone() } else { format!("{path}/{name}") }) };
                        stack.push((e.path(), n, p));
                    } else if let Some(stem) = name.strip_suffix(".bin").filter(|_| !ns.is_empty()) {
                        out.push(format!("{ns}:{}", if path.is_empty() { stem.to_string() } else { format!("{path}/{stem}") }));
                    }
                }
            }
        }
        out.sort();
        out.dedup();
        out
    }

    /// Les epreuves que choisit un motif (ResourceSelectorArgument) ; aucune : une erreur.
    fn select_tests(&self, word: &str) -> Result<Vec<String>, String> {
        let pattern = selector(word);
        let found: Vec<String> = self.test_ids().into_iter().filter(|id| wildcard(id, &pattern)).collect();
        if found.is_empty() {
            return Err(format!("Aucune épreuve ne correspond à « {pattern} »"));
        }
        Ok(found)
    }

    /// Les shiken a moins de `radius` blocs de `from` (StructureUtils.findTestBlocks).
    pub(crate) fn shiken_around(&self, from: [i32; 3], radius: i32) -> Vec<[i32; 3]> {
        let r2 = radius as i64 * radius as i64;
        let (c0, c1) = ((from[0] - radius) >> 4, (from[0] + radius) >> 4);
        let (d0, d1) = ((from[2] - radius) >> 4, (from[2] + radius) >> 4);
        let mut out = Vec::new();
        for (key, ch) in &self.world.chunks {
            if key.0 < c0 || key.0 > c1 || key.1 < d0 || key.1 > d1 {
                continue;
            }
            for i in ch.c.text.keys() {
                let i = *i as i32;
                let p = [key.0 * 16 + (i & 15), i >> 8, key.1 * 16 + ((i >> 4) & 15)];
                let d: i64 = (0..3).map(|a| ((p[a] - from[a]) as i64).pow(2)).sum();
                if d <= r2 && self.world.get(p).map(|x| x.0) == Some(ks::SHIKEN) {
                    out.push(p);
                }
            }
        }
        out.sort();
        out
    }

    fn trial_at(&self, pos: [i32; 3]) -> Trial {
        Trial::decode(self.world.text(pos).unwrap_or(""))
    }

    /// La boite d'une epreuve posee : son modele, tourne, au-dessus du shiken ; sans modele, la case du dessus.
    pub(crate) fn trial_box(&mut self, pos: [i32; 3]) -> ([i32; 3], [i32; 3]) {
        let t = self.trial_at(pos);
        let size = hg::valid_name(&t.model).then(|| self.hinagata_model(&t.model)).flatten().map_or([1, 1, 1], |m| m.size);
        hg::placed_box(ks::origin(pos), size, 0, t.rotation)
    }

    fn here(&self, id: u32) -> [i32; 3] {
        let p = self.source(id).pos;
        [p[0].floor() as i32, p[1].floor() as i32, p[2].floor() as i32]
    }

    /// Le shiken le plus proche, a 15 blocs (a la distance de Manhattan).
    fn nearest_shiken(&self, id: u32) -> Vec<[i32; 3]> {
        let at = self.here(id);
        let manhattan = |p: &[i32; 3]| (0..3).map(|a| (p[a] - at[a]).abs()).sum::<i32>();
        self.shiken_around(at, NEAREST).into_iter().min_by_key(manhattan).into_iter().collect()
    }

    /// Le shiken dont on regarde l'epreuve, a 250 blocs (StructureUtils.lookedAtTestPos).
    fn looked_shiken(&mut self, id: u32) -> Vec<[i32; 3]> {
        let src = self.source(id);
        let at = self.here(id);
        let eye = Vec3::from(src.pos) + Vec3::Y * src.who.map_or(0.0, |e| self.ent_eye(e));
        let (fwd, _, _) = crate::ordres::axes(src.rot);
        let mut hit: Vec<([i32; 3], i64)> = Vec::new();
        for p in self.shiken_around(at, AROUND) {
            let (lo, hi) = self.trial_box(p);
            if clip(eye, fwd * AROUND as f64, lo, hi) {
                hit.push((p, (0..3).map(|a| ((p[a] - at[a]) as i64).pow(2)).sum()));
            }
        }
        hit.sort_by_key(|h| h.1);
        hit.into_iter().take(1).map(|h| h.0).collect()
    }

    /// Les shiken que vise un mot : `proche`, `ici`, `vise`.
    fn found(&mut self, id: u32, how: &str) -> Vec<[i32; 3]> {
        match how {
            "proche" => self.nearest_shiken(id),
            "vise" => self.looked_shiken(id),
            _ => self.shiken_around(self.here(id), AROUND),
        }
    }

    /// Ou commence la grille : la colonne du joueur au niveau du sol, trois blocs plus au sud (createTestPositionAround).
    fn grid_corner(&mut self, id: u32) -> [i32; 3] {
        let at = self.here(id);
        let z = at[2] + 3;
        self.world.ensure((at[0] >> 4, z >> 4));
        let mut y = shared::chunk::H as i32 - 1;
        while y > 0 && self.world.get([at[0], y, z]).map_or(true, |b| b.0 == AIR) {
            y -= 1;
        }
        // WORLD_SURFACE : la case au-dessus du plus haut bloc.
        [at[0], y + 1, z]
    }

    /// FailedTestTracker : les epreuves echouees de la derniere serie.
    fn remember_failure(&mut self, model: &str, required: bool) {
        if !self.failed_tests.iter().any(|f| f.0 == model) {
            self.failed_tests.push((model.to_string(), required));
        }
    }

    /// GameTestTicker.clear : plus rien ne tourne.
    fn stop_tests(&mut self) {
        for r in std::mem::take(&mut self.trials) {
            if let Some((ks::SHIKEN, m)) = self.world.get(r.pos) {
                self.world.set(r.pos, ks::SHIKEN, (m & !3) | ks::IDLE);
            }
        }
        self.series = None;
    }

    /// /epreuve ...
    pub(crate) fn cmd_test(&mut self, id: u32, args: &[&str]) -> Result<String, String> {
        let usage = "/epreuve lancer|lancer_plusieurs|lancer_ici|lancer_proche|lancer_vise|relancer_echecs|verifier|trouver|remettre_proche|remettre_ici|remettre_vise|effacer_vise|effacer_ici|effacer_tout|arreter|pos|creer …";
        let sub = args.first().copied().ok_or(usage)?;
        let int = |k: usize| -> Result<Option<i32>, String> { args.get(k).map(|w| w.parse::<i32>().map_err(|_| format!("Nombre entier attendu : « {w} »"))).transpose() };
        let boolean = |k: usize| -> Result<Option<bool>, String> {
            args.get(k)
                .map(|w| match *w {
                    "true" | "vrai" | "oui" => Ok(true),
                    "false" | "faux" | "non" => Ok(false),
                    o => Err(format!("Booléen attendu : « {o} » n'est ni vrai ni faux")),
                })
                .transpose()
        };
        // [fois] [jusqu_a_l_echec] [rotation] [par_rangee], a partir du mot `k`.
        let retry_from = |k: usize| -> Result<(Retry, i32, usize), String> {
            let tries = int(k)?;
            if tries.is_some_and(|t| t < 0) {
                return Err("Le nombre de fois ne peut pas être négatif".into());
            }
            let halt = boolean(k + 1)?;
            let retry = match (tries, halt) {
                (None, _) => Retry::ONCE,
                (Some(t), h) => Retry { tries: t as u32, halt: h.unwrap_or(false) },
            };
            Ok((retry, int(k + 2)?.unwrap_or(0), int(k + 3)?.map_or(PER_ROW, |n| n.max(1) as usize)))
        };
        match sub {
            "lancer" | "run" => {
                let ids = self.select_tests(args.get(1).ok_or("/epreuve lancer <épreuves> [fois] [jusqu_a_l_echec] [rotation] [par_rangée]")?)?;
                let (retry, rot, per_row) = retry_from(2)?;
                let jobs = ids.into_iter().map(|m| Job::New(m, rotation_steps(rot))).collect();
                self.start_series(id, jobs, retry, per_row)
            }
            "lancer_plusieurs" | "runmultiple" => {
                let ids = self.select_tests(args.get(1).ok_or("/epreuve lancer_plusieurs <épreuves> [nombre]")?)?;
                let n = int(2)?.unwrap_or(1).max(0) as usize;
                let jobs = (0..n).flat_map(|_| ids.iter().map(|m| Job::New(m.clone(), 0))).collect();
                self.start_series(id, jobs, Retry::ONCE, PER_ROW)
            }
            "lancer_ici" | "runthese" | "lancer_proche" | "runclosest" | "lancer_vise" | "runthat" => {
                let how = match sub {
                    "lancer_ici" | "runthese" => "ici",
                    "lancer_proche" | "runclosest" => "proche",
                    _ => "vise",
                };
                let (retry, _, _) = retry_from(1)?;
                let jobs = self.found(id, how).into_iter().map(Job::At).collect();
                self.start_series(id, jobs, retry, PER_ROW)
            }
            "relancer_echecs" | "runfailed" => {
                let only_required = boolean(1)?.unwrap_or(false);
                let (retry, rot, per_row) = retry_from(2)?;
                let jobs = self.failed_tests.iter().filter(|f| !only_required || f.1).map(|f| Job::New(f.0.clone(), rotation_steps(rot))).collect();
                self.start_series(id, jobs, retry, per_row)
            }
            "verifier" | "verify" => {
                let ids = self.select_tests(args.get(1).ok_or("/epreuve verifier <épreuves>")?)?;
                self.verify(id, ids)
            }
            "trouver" | "locate" => {
                let ids = self.select_tests(args.get(1).ok_or("/epreuve trouver <épreuves>")?)?;
                self.locate_tests(id, &ids)
            }
            "remettre_proche" | "resetclosest" | "remettre_ici" | "resetthese" | "remettre_vise" | "resetthat" => {
                let how = if sub.ends_with("proche") || sub == "resetclosest" { "proche" } else if sub.ends_with("vise") || sub == "resetthat" { "vise" } else { "ici" };
                self.stop_tests();
                let found = self.found(id, how);
                let mut n = 0;
                for p in found {
                    // TestInstanceBlockEntity.resetTest : la nouvelle va a qui la demande.
                    match self.shiken_reset(p) {
                        Ok(_) => self.tell(id, &format!("Épreuve « {} » remise en place", hg::full_name(&self.trial_at(p).model)), chat::INFO),
                        Err(e) => self.tell(id, &e, chat::ERROR),
                    }
                    n += 1;
                }
                // Comme Minecraft, `reset` sans epreuve dit qu'il n'y a rien a effacer.
                if n == 0 {
                    return Err("Aucune épreuve à effacer n'a été trouvée".into());
                }
                Ok(format!("{n} structure(s) remise(s) en place"))
            }
            "effacer_vise" | "clearthat" | "effacer_ici" | "clearthese" | "effacer_tout" | "clearall" => {
                self.stop_tests();
                let found = match sub {
                    "effacer_vise" | "clearthat" => self.found(id, "vise"),
                    "effacer_ici" | "clearthese" => self.found(id, "ici"),
                    _ => {
                        let r = int(1)?.map_or(AROUND, |r| r.clamp(0, CLEAR_MAX));
                        self.shiken_around(self.here(id), r)
                    }
                };
                for &p in &found {
                    let bbox = self.trial_box(p);
                    self.clear_box(bbox);
                    self.world.set(p, AIR, 0);
                    self.world.set_text(p, "");
                }
                if found.is_empty() {
                    return Err("Aucune épreuve à effacer n'a été trouvée".into());
                }
                Ok(format!("{} structure(s) effacée(s)", found.len()))
            }
            "arreter" | "stop" => {
                self.stop_tests();
                Ok(String::new())
            }
            "pos" => self.test_pos(id, args.get(1).copied().unwrap_or("pos")),
            "creer" | "create" => {
                let name = args.get(1).ok_or("/epreuve creer <nom> [largeur [hauteur profondeur]]")?;
                if !hg::valid_name(name) {
                    return Err(format!("Nom invalide : {name}"));
                }
                let w = int(2)?.unwrap_or(CREATE_SIZE);
                let size = match (int(3)?, int(4)?) {
                    (Some(h), Some(d)) => [w, h, d],
                    _ => [w, w, w],
                };
                if size.iter().any(|v| *v > CREATE_MAX) {
                    return Err(format!("La taille de la structure doit être inférieure à {CREATE_MAX} blocs sur chaque axe"));
                }
                self.create_test(id, &hg::full_name(name), size)
            }
            _ => Err(usage.into()),
        }
    }

    /// Vide une boite (StructureUtils.clearSpaceForStructure) : blocs, contenus, creatures.
    fn clear_box(&mut self, bbox: ([i32; 3], [i32; 3])) {
        for x in bbox.0[0]..bbox.1[0] {
            for y in bbox.0[1]..bbox.1[1] {
                for z in bbox.0[2]..bbox.1[2] {
                    self.world.ensure((x >> 4, z >> 4));
                    self.world.chests.remove(&[x, y, z]);
                    self.world.set_text([x, y, z], "");
                    self.world.set([x, y, z], AIR, 0);
                }
            }
        }
        let inside = |p: Vec3| (0..3).all(|a| p[a].floor() as i32 >= bbox.0[a] && (p[a].floor() as i32) < bbox.1[a]);
        self.mobs.retain(|m| !inside(m.pos));
    }

    /// Lance une serie (TestCommand.run) : ce qui tournait s'arrete, les echecs d'avant s'oublient.
    fn start_series(&mut self, id: u32, jobs: Vec<Job>, retry: Retry, per_row: usize) -> Result<String, String> {
        self.stop_tests();
        if jobs.is_empty() {
            return Ok("Aucune épreuve à lancer".into());
        }
        self.failed_tests.clear();
        let n = jobs.len();
        let first = if jobs.iter().any(|j| matches!(j, Job::New(..))) { self.grid_corner(id) } else { self.here(id) };
        let batches = jobs.chunks(BATCH).map(|c| c.to_vec()).collect();
        self.series = Some(Series { source: id, batches, batch_no: 0, active: Vec::new(), rerun: Vec::new(), retry, halt_on_error: false, clear_between: false, last: Vec::new(), first, next: first, row_z: first[2], in_row: 0, per_row, total: 0, failed_required: 0, failed_optional: 0 });
        self.next_batch();
        Ok(format!("Lancement de {n} épreuve(s)..."))
    }

    /// TestCommand.verify : chaque epreuve dans ses quatre rotations, cent fois chacune, par lots que l'on vide entre
    /// deux ; le premier echec arrete tout.
    fn verify(&mut self, id: u32, ids: Vec<String>) -> Result<String, String> {
        self.stop_tests();
        self.failed_tests.clear();
        let mut batches = VecDeque::new();
        for m in &ids {
            for rot in 0..4u8 {
                batches.push_back((0..VERIFY_COPIES).map(|_| Job::New(m.clone(), rot)).collect());
            }
        }
        let first = self.grid_corner(id);
        self.series = Some(Series { source: id, batches, batch_no: 0, active: Vec::new(), rerun: Vec::new(), retry: Retry::ONCE, halt_on_error: true, clear_between: true, last: Vec::new(), first, next: first, row_z: first[2], in_row: 0, per_row: VERIFY_PER_ROW, total: 0, failed_required: 0, failed_optional: 0 });
        self.next_batch();
        Ok(String::new())
    }

    /// Le lot suivant de la serie ; s'il n'y en a plus, le bilan.
    fn next_batch(&mut self) {
        let Some(mut s) = self.series.take() else { return };
        let Some(jobs) = s.batches.pop_front() else {
            self.series = Some(s);
            return self.summary();
        };
        if s.clear_between {
            for (p, b) in std::mem::take(&mut s.last) {
                self.clear_box(b);
                self.world.set(p, AIR, 0);
                self.world.set_text(p, "");
            }
            (s.next, s.row_z, s.in_row) = (s.first, s.first[2], 0);
        }
        self.tell(s.source, &format!("Début de l'environnement {ENVIRONMENT}, lot {}", s.batch_no), chat::INFO);
        s.batch_no += 1;
        let mut started = Vec::new();
        for job in jobs {
            let pos = match job {
                Job::At(p) => {
                    let t = self.trial_at(p);
                    if !hg::valid_name(&t.model) || self.hinagata_model(&t.model).is_none() {
                        self.tell(s.source, &format!("La structure d'épreuve {} est introuvable", hg::full_name(&t.model)), chat::ERROR);
                        continue;
                    }
                    p
                }
                Job::New(model, rot) => {
                    let Some(m) = self.hinagata_model(&model) else {
                        self.tell(s.source, &format!("La structure d'épreuve {model} est introuvable"), chat::ERROR);
                        continue;
                    };
                    // La place dans la grille : le shiken au coin nord-ouest, son modele au-dessus.
                    let p = s.next;
                    self.world.ensure((p[0] >> 4, p[2] >> 4));
                    self.world.set(p, ks::SHIKEN, 0);
                    self.world.set_text(p, &Trial { model: model.clone(), rotation: rot, ..Default::default() }.encode());
                    let b = hg::placed_box(ks::origin(p), m.size, 0, rot);
                    let (w, d) = (b.1[0] - b.0[0], b.1[2] - b.0[2]);
                    s.row_z = s.row_z.max(p[2] + d);
                    s.next[0] += w + COLUMN_GAP;
                    s.in_row += 1;
                    if s.in_row >= s.per_row {
                        s.in_row = 0;
                        s.next = [s.first[0], s.next[1], s.row_z + ROW_GAP];
                        s.row_z = s.next[2];
                    }
                    s.last.push((p, b));
                    p
                }
            };
            let t = self.trial_at(pos);
            s.active.push(Track { pos, model: hg::full_name(&t.model), attempts: 0, successes: 0, required: t.required });
            s.total += 1;
            started.push(pos);
        }
        self.series = Some(s);
        for p in started {
            if let Err(e) = self.shiken_run(p) {
                let src = self.series.as_ref().map_or(0, |s| s.source);
                self.tell(src, &e, chat::ERROR);
                self.test_done(p, false);
            }
        }
        if self.series.as_ref().is_some_and(|s| s.active.is_empty()) {
            self.next_batch();
        }
    }

    /// Une epreuve de la serie a fini (GameTestRunner, MultipleTestTracker) : la rejouer, ou passer a la suite.
    pub(crate) fn test_done(&mut self, pos: [i32; 3], passed: bool) {
        let Some(s) = self.series.as_mut() else { return };
        let Some(k) = s.active.iter().position(|t| t.pos == pos) else { return };
        let t = &mut s.active[k];
        t.attempts += 1;
        t.successes += passed as u32;
        let (model, required) = (t.model.clone(), t.required);
        if !passed {
            if required {
                s.failed_required += 1;
            } else {
                s.failed_optional += 1;
            }
        }
        let again = s.retry.more(t.attempts, t.successes);
        let halt = !passed && s.halt_on_error;
        if again && !halt {
            // Rejouee : une epreuve de plus au compte (testAddedForRerun).
            s.total += 1;
            s.rerun.push(pos);
        } else {
            s.active.remove(k);
        }
        if !passed {
            self.remember_failure(&model, required);
        }
        if halt {
            let s = self.series.as_mut().unwrap();
            s.batches.clear();
            s.rerun.clear();
            let rest: Vec<[i32; 3]> = s.active.drain(..).map(|t| t.pos).collect();
            self.trials.retain(|r| !rest.contains(&r.pos));
            return self.summary();
        }
    }

    /// Chaque tick : les epreuves a rejouer, et le lot suivant quand celui-ci a fini.
    pub(crate) fn tick_series(&mut self) {
        let Some(s) = self.series.as_mut() else { return };
        let again = std::mem::take(&mut s.rerun);
        let empty = s.active.is_empty();
        for p in again {
            if self.shiken_run(p).is_err() {
                self.test_done(p, false);
            }
        }
        if empty {
            self.next_batch();
        }
    }

    /// Le bilan de la serie (TestSummaryDisplayer).
    fn summary(&mut self) {
        let Some(s) = self.series.take() else { return };
        self.tell(s.source, &format!("Épreuves terminées ! {} épreuve(s) lancée(s)", s.total), chat::INFO);
        if s.failed_required > 0 {
            self.tell(s.source, &format!("{} épreuve(s) requise(s) échouée(s) :(", s.failed_required), chat::ERROR);
        } else {
            self.tell(s.source, "§aToutes les épreuves requises ont réussi :)", chat::INFO);
        }
        if s.failed_optional > 0 {
            self.tell(s.source, &format!("{} épreuve(s) facultative(s) échouée(s)", s.failed_optional), chat::INFO);
        }
    }

    /// TestCommand.locate : les shiken alentour qui portent ces epreuves, avec un lien pour s'y rendre.
    fn locate_tests(&mut self, id: u32, ids: &[String]) -> Result<String, String> {
        self.tell(id, "Recherche des structures d'épreuve. Cela peut prendre un moment...", chat::INFO);
        let at = self.here(id);
        let mut n = 0;
        for p in self.shiken_around(at, AROUND) {
            let t = self.trial_at(p);
            if !ids.contains(&hg::full_name(&t.model)) {
                continue;
            }
            let (v, yaw) = viewpoint(p, t.rotation);
            let link = shared::texte::event(shared::texte::EV_HOVER, "Cliquer pour s'y téléporter", &shared::texte::event(shared::texte::EV_SUGGEST, &format!("/tp @s {} {} {} {yaw} 0", v[0], v[1], v[2]), &format!("§a[{}, {}, {} ->[{}]]§r", p[0], p[1], p[2], dim_name(self.dim))));
            let d = (((at[0] - p[0]) as f64).powi(2) + ((at[2] - p[2]) as f64).powi(2)).sqrt().floor() as i64;
            self.tell(id, &format!("Structure trouvée en : {link} (distance : {d})"), chat::INFO);
            n += 1;
        }
        if n == 0 {
            return Err("Aucune instance d'épreuve trouvée".into());
        }
        Ok(format!("Recherche terminée : {n} structure(s) trouvée(s)"))
    }

    /// TestCommand.showPos : la case que l'on regarde (a dix blocs), comptee depuis le coin de son epreuve.
    fn test_pos(&mut self, id: u32, var: &str) -> Result<String, String> {
        let src = self.source(id);
        let eye = Vec3::from(src.pos) + Vec3::Y * src.who.map_or(0.0, |e| self.ent_eye(e));
        let (fwd, _, _) = crate::ordres::axes(src.rot);
        let mut target = (eye + fwd * PICK).floor();
        let mut t = 0.0;
        while t <= PICK {
            let q = (eye + fwd * t).floor();
            let c = [q.x as i32, q.y as i32, q.z as i32];
            if self.world.get(c).is_some_and(|b| !matches!(b.0, AIR | blocks::WATER | blocks::LAVA)) {
                target = q;
                break;
            }
            t += 0.05;
        }
        let tp = [target.x as i32, target.y as i32, target.z as i32];
        let inside = |srv: &mut Server, r: i32| srv.shiken_around(tp, r).into_iter().find(|p| {
            let b = srv.trial_box(*p);
            (0..3).all(|a| tp[a] >= b.0[a] && tp[a] < b.1[a])
        });
        let Some(p) = inside(self, NEAREST).or_else(|| inside(self, AROUND)) else {
            return Err(format!("Impossible de trouver une instance d'épreuve qui contient {}, {}, {}", tp[0], tp[1], tp[2]));
        };
        let o = ks::origin(p);
        let rel = [tp[0] - o[0], tp[1] - o[1], tp[2] - o[2]];
        let code = format!("final BlockPos {var} = new BlockPos({}, {}, {});", rel[0], rel[1], rel[2]);
        let coords = shared::texte::event(shared::texte::EV_HOVER, "Cliquer pour copier", &shared::texte::event(shared::texte::EV_COPY, &code, &format!("§a§l{}, {}, {}§r", rel[0], rel[1], rel[2])));
        Ok(format!("Position relative à {} : {coords}", hg::full_name(&self.trial_at(p).model)))
    }

    /// TestCommand.createNewStructure : un shiken devant le joueur, son epreuve vide de la taille dite, un sol de roche
    /// mere sous elle.
    fn create_test(&mut self, id: u32, name: &str, size: [i32; 3]) -> Result<String, String> {
        let p = self.grid_corner(id);
        self.world.ensure((p[0] >> 4, p[2] >> 4));
        self.world.set(p, ks::SHIKEN, 0);
        self.world.set_text(p, &Trial { model: name.to_string(), ..Default::default() }.encode());
        if self.hinagata_model(name).is_none() {
            self.hinagata.insert(name.to_string(), crate::hinagata::Model { size, ..Default::default() });
        }
        let o = ks::origin(p);
        for x in 0..size[0].max(1) {
            for z in 0..size[2].max(1) {
                self.world.ensure(((o[0] + x) >> 4, (o[2] + z) >> 4));
                self.world.set([o[0] + x, o[1], o[2] + z], blocks::BEDROCK, 0);
            }
        }
        Ok(format!("Épreuve {name} préparée"))
    }
}

/// Le nom d'un monde, comme le chemin de sa dimension dans Minecraft.
fn dim_name(dim: u8) -> &'static str {
    match dim {
        shared::gen::ABYSS => "yomi",
        shared::gen::ZENITH => "takama",
        _ => "surface",
    }
}

/// Le rayon `from` → `from + d` traverse-t-il la boite [lo, hi) ? (AABB.clip)
pub fn clip(from: Vec3, d: Vec3, lo: [i32; 3], hi: [i32; 3]) -> bool {
    let (mut t0, mut t1) = (0.0f64, 1.0f64);
    for a in 0..3 {
        let (l, h) = (lo[a] as f64, hi[a] as f64);
        if d[a].abs() < 1e-12 {
            if from[a] < l || from[a] > h {
                return false;
            }
            continue;
        }
        let (mut u, mut v) = ((l - from[a]) / d[a], (h - from[a]) / d[a]);
        if u > v {
            std::mem::swap(&mut u, &mut v);
        }
        t0 = t0.max(u);
        t1 = t1.min(v);
        if t0 > t1 {
            return false;
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn player(srv: &mut Server, pos: [f64; 3]) {
        let (tx, _rx) = std::sync::mpsc::channel();
        let mut c = crate::Client::new(tx, pos);
        (c.ready, c.mode, c.name) = (true, shared::rules::CREATIVE, "Kuro".into());
        srv.clients.insert(1, c);
        srv.rules.cheats = true;
    }

    fn ticks(srv: &mut Server, n: usize) {
        for _ in 0..n {
            srv.tick_signal();
            srv.tick_trials();
            srv.tick_series();
        }
    }

    /// G98 : les regles de /test : motifs, essais, rotations, regard depuis une epreuve, rayon dans une boite.
    #[test]
    fn test_rules_like_minecraft() {
        assert!(wildcard("epicube:demo/reussite", "epicube:*"));
        assert!(wildcard("epicube:demo/reussite", "epicube:demo/?eussite"));
        assert!(!wildcard("epicube:demo/reussite", "minecraft:*"));
        assert!(wildcard("a:b", "*:b") && !wildcard("a:b", "a:B"));
        assert_eq!(selector("*"), "epicube:*");
        assert_eq!((rotation_steps(-1), rotation_steps(5)), (3, 1));
        // RetryOptions : sans fin (0), jusqu'au premier echec.
        assert!(!Retry::ONCE.more(1, 1));
        assert!(Retry { tries: 3, halt: false }.more(2, 1));
        assert!(!Retry { tries: 3, halt: true }.more(2, 1));
        assert!(Retry { tries: 0, halt: false }.more(100, 3));
        assert_eq!(viewpoint([10, 5, 10], 0), ([10, 5, 7], 0));
        assert_eq!(viewpoint([10, 5, 10], 1), ([13, 5, 10], 90));
        assert!(clip(Vec3::new(0.5, 0.5, -5.0), Vec3::new(0.0, 0.0, 10.0), [0, 0, 0], [1, 1, 1]));
        assert!(!clip(Vec3::new(3.5, 0.5, -5.0), Vec3::new(0.0, 0.0, 10.0), [0, 0, 0], [1, 1, 1]));
    }

    /// G98 : /epreuve lance par le nom (en grille), sur place, rejoue, se souvient des echecs, trouve, remet, efface,
    /// cree, et fait son bilan.
    #[test]
    fn test_command_like_minecraft() {
        let mut srv = Server::new(7, None);
        srv.world.ensure((0, 0));
        player(&mut srv, [8.5, 201.0, 8.5]);
        let (ok, ko) = crate::kensa::demo_models();
        srv.hinagata.insert("epicube:essai/ok".into(), ok);
        srv.hinagata.insert("epicube:essai/ko".into(), ko);
        assert_eq!(srv.test_ids(), vec!["epicube:essai/ko".to_string(), "epicube:essai/ok".to_string()]);
        assert!(srv.command(1, "Kuro", "epreuve lancer minecraft:*").unwrap_err().contains("Aucune épreuve"));
        // Les deux par leur nom : en grille devant le joueur.
        assert_eq!(srv.command(1, "Kuro", "epreuve lancer essai/*").unwrap(), "Lancement de 2 épreuve(s)...");
        let s = srv.series.as_ref().unwrap();
        assert_eq!(s.active.len(), 2);
        // Dans l'ordre des noms : ko, puis ok.
        let (b, a) = (s.active[0].pos, s.active[1].pos);
        assert_eq!((b[0], b[2]), (8, 11));
        assert_eq!(a[0], b[0] + 3 + COLUMN_GAP, "la seconde, apres la largeur de la premiere et cinq blocs");
        ticks(&mut srv, 140);
        assert!(srv.series.is_none(), "le bilan est fait");
        assert_eq!(srv.failed_tests, vec![("epicube:essai/ko".to_string(), true)]);
        // Rejouer l'echec trois fois sans s'arreter : trois essais au compte.
        assert_eq!(srv.command(1, "Kuro", "epreuve relancer_echecs faux 3 faux").unwrap(), "Lancement de 1 épreuve(s)...");
        let p = srv.series.as_ref().unwrap().active[0].pos;
        for _ in 0..400 {
            ticks(&mut srv, 1);
            if srv.series.is_none() {
                break;
            }
            assert!(srv.series.as_ref().unwrap().total <= 3);
        }
        assert_eq!(srv.world.get(p).map(|x| x.1 & 3), Some(ks::FAILED));
        // Celle que l'on a sous la main, sur place ; la plus proche.
        srv.clients.get_mut(&1).unwrap().pos = [a[0] as f64 + 0.5, a[1] as f64 + 3.0, a[2] as f64 - 2.0];
        assert_eq!(srv.command(1, "Kuro", "epreuve lancer_proche").unwrap(), "Lancement de 1 épreuve(s)...");
        assert_eq!(srv.series.as_ref().unwrap().active[0].pos, a);
        ticks(&mut srv, 20);
        assert!(srv.series.is_none());
        assert_eq!(srv.world.get(a).map(|x| x.1 & 3), Some(ks::PASSED));
        // Les trouver ; les remettre ; la position relative de ce que l'on regarde.
        assert_eq!(srv.command(1, "Kuro", "epreuve trouver essai/ok").unwrap(), "Recherche terminée : 1 structure(s) trouvée(s)");
        assert!(srv.command(1, "Kuro", "epreuve trouver essai/k?").unwrap().contains("2 structure(s)"));
        assert_eq!(srv.command(1, "Kuro", "epreuve remettre_ici").unwrap(), "3 structure(s) remise(s) en place");
        {
            let c = srv.clients.get_mut(&1).unwrap();
            c.pos = [a[0] as f64 + 2.5, a[1] as f64 + 1.5 - 1.62, a[2] as f64 - 3.5];
            (c.yaw, c.pitch) = (0.0, 0.0);
        }
        let said = srv.command(1, "Kuro", "epreuve pos ici").unwrap();
        assert_eq!(shared::texte::strip(&said), "Position relative à epicube:essai/ok : 2, 0, 0");
        assert!(shared::texte::events(&said).iter().any(|e| e.2 == shared::texte::EV_COPY && e.3 == "final BlockPos ici = new BlockPos(2, 0, 0);"));
        // Verifier : quatre rotations, cent copies ; la premiere qui echoue arrete tout.
        assert_eq!(srv.command(1, "Kuro", "epreuve verifier essai/ko").unwrap(), "");
        assert_eq!(srv.series.as_ref().unwrap().active.len(), VERIFY_COPIES);
        ticks(&mut srv, 140);
        assert!(srv.series.is_none(), "un echec arrete la verification");
        // Arreter, effacer, creer.
        assert_eq!(srv.command(1, "Kuro", "epreuve arreter").unwrap(), "");
        assert!(srv.command(1, "Kuro", "epreuve effacer_tout").unwrap().ends_with("structure(s) effacée(s)"));
        assert!(srv.world.get(a).is_some_and(|x| x.0 == AIR));
        assert!(srv.command(1, "Kuro", "epreuve effacer_tout").unwrap_err().contains("Aucune épreuve"));
        assert!(srv.command(1, "Kuro", "epreuve creer neuve 49").unwrap_err().contains("48"));
        assert_eq!(srv.command(1, "Kuro", "epreuve creer neuve 3 2 4").unwrap(), "Épreuve epicube:neuve préparée");
        let p = srv.shiken_around(srv.here(1), 20)[0];
        assert_eq!(srv.world.get([p[0] + 2, p[1] + 1, p[2] + 3]).map(|x| x.0), Some(blocks::BEDROCK));
        assert_eq!(srv.hinagata["epicube:neuve"].size, [3, 2, 4]);
    }
}
