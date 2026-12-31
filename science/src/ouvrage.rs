//! L'ouvrage : ce que l'on batit a l'atelier, cube par cube, sur un terrain borne. Tous ses cubes ont la meme taille, de treize
//! nanometres a quatre metres. Pour le noyau, il se coupe en modules de seize cubes : des pieces comme les autres. Il retient aussi
//! l'ordre ou on l'a bati : ses etapes, que suit celui qui le refait.
use crate::geometrie::*;
use crate::informatique::paquet;
use crate::plan::*;
use std::collections::BTreeMap;

/// Le plus grand cote d'un ouvrage (cubes), ses modules pleins, ses corps et ses etapes, au plus.
pub const COTE_MAX: usize = 128;
pub const MODULES_MAX: usize = 256;
pub const PALETTE_MAX: usize = 240;
pub const ETAPES_MAX: usize = 60;
pub const NOTE_MAX: usize = 300;
/// Ce qu'un ouvrage ecrit pese au plus (octets).
pub const OCTETS_MAX: usize = 400 << 10;
/// Combien de blocs du monde un gros ouvrage peut remplir.
pub const BLOCS_MAX: usize = 4096;
/// Les cotes de cube que l'on choisit (nm).
pub const COTES: [u32; 30] = [
    13, 40, 100, 200, 500, 1_000, 2_000, 5_000, 10_000, 20_000, 50_000, 100_000, 200_000, 500_000, 1_000_000, 2_000_000, 5_000_000, 10_000_000, 12_500_000, 15_625_000, 25_000_000, 31_250_000, PAS, 125_000_000, 250_000_000,
    500_000_000, 1_000_000_000, 2_000_000_000, 4_000_000_000, 0,
];
pub fn cotes() -> &'static [u32] {
    &COTES[..COTES.len() - 1]
}
/// Les cotes que prennent les schemas du jeu, en plus de ceux-la : la serie de Renard R10, dix pas par decade, celle des vraies cotes
/// de fabrication (ISO 3), en millimetres.
pub const RENARD: [u32; 23] = [
    1_000_000, 1_250_000, 1_600_000, 2_000_000, 2_500_000, 3_150_000, 4_000_000, 5_000_000, 6_300_000, 8_000_000, 10_000_000, 12_500_000, 16_000_000, 20_000_000, 25_000_000, 31_500_000, 40_000_000,
    50_000_000, 62_500_000, 80_000_000, 100_000_000, 125_000_000, 250_000_000,
];
pub fn pas_permis(pas: u32) -> bool {
    cotes().contains(&pas) || RENARD.contains(&pas)
}

type M3 = [u8; 3];

#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Etape {
    pub nom: String,
    pub note: String,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Ouvrage {
    pub nom: String,
    /// Le cote d'un cube (nm).
    pub pas: u32,
    pub dims: [usize; 3],
    pub corps: Vec<Corps>,
    /// De chaque cube : 0, l'air ; sinon le rang de son corps, plus un. Puis l'etape ou il se pose.
    pub cases: Vec<u8>,
    pub quand: Vec<u8>,
    pub etapes: Vec<Etape>,
    /// Comment les faces d'un module tiennent a ses voisins, quand elles ne sont pas soudees.
    pub liaisons: BTreeMap<(M3, u8), Liaison>,
    pub gravures: BTreeMap<M3, Gravure>,
}

impl Ouvrage {
    pub fn neuf(nom: &str, pas: u32, dims: [usize; 3]) -> Ouvrage {
        let dims = dims.map(|d| d.clamp(1, COTE_MAX));
        let n = dims.iter().product();
        Ouvrage { nom: nom.into(), pas, dims, corps: Vec::new(), cases: vec![0; n], quand: vec![0; n], etapes: vec![Etape::default()], liaisons: BTreeMap::new(), gravures: BTreeMap::new() }
    }
    #[inline]
    pub fn i(&self, p: [usize; 3]) -> usize {
        p[0] + self.dims[0] * (p[2] + self.dims[2] * p[1])
    }
    #[inline]
    pub fn p(&self, i: usize) -> [usize; 3] {
        [i % self.dims[0], i / (self.dims[0] * self.dims[2]), i / self.dims[0] % self.dims[2]]
    }
    /// Le rang de ce cube, s'il est sur le terrain.
    pub fn dedans(&self, p: P3) -> Option<usize> {
        (0..3).all(|k| p[k] >= 0 && (p[k] as usize) < self.dims[k]).then(|| self.i(p.map(|x| x as usize)))
    }
    pub fn corps_de(&self, i: usize) -> Option<&Corps> {
        self.cases[i].checked_sub(1).and_then(|k| self.corps.get(k as usize))
    }
    pub fn corps_en(&self, p: P3) -> Option<&Corps> {
        self.dedans(p).and_then(|i| self.corps_de(i))
    }
    /// Le numero d'un corps, ajoute s'il est nouveau ; None : il y en a deja trop.
    pub fn numero(&mut self, c: Corps) -> Option<u8> {
        if let Some(k) = self.corps.iter().position(|x| *x == c) {
            return Some(k as u8 + 1);
        }
        (self.corps.len() < PALETTE_MAX).then(|| {
            self.corps.push(c);
            self.corps.len() as u8
        })
    }
    /// Pose ce corps, a cette etape, partout ou `ou` le veut.
    pub fn remplir(&mut self, c: Corps, etape: u8, ou: impl Fn([usize; 3]) -> bool) -> &mut Ouvrage {
        if let Some(n) = self.numero(c) {
            for i in 0..self.cases.len() {
                if ou(self.p(i)) {
                    (self.cases[i], self.quand[i]) = (n, etape);
                }
            }
        }
        self
    }
    pub fn vider(&mut self, ou: impl Fn([usize; 3]) -> bool) -> &mut Ouvrage {
        for i in 0..self.cases.len() {
            if ou(self.p(i)) {
                self.cases[i] = 0;
            }
        }
        self
    }
    pub fn etape(&mut self, nom: &str, note: &str) -> u8 {
        let e = Etape { nom: nom.into(), note: note.into() };
        if self.etapes.len() == 1 && self.etapes[0] == Etape::default() {
            self.etapes[0] = e;
        } else {
            self.etapes.push(e);
        }
        self.etapes.len() as u8 - 1
    }
    pub fn vide(&self) -> bool {
        self.cases.iter().all(|c| *c == 0)
    }
    pub fn pleins(&self) -> usize {
        self.cases.iter().filter(|c| **c != 0).count()
    }
    /// Le coin bas et le coin haut (compris) de ce qui est bati.
    pub fn bornes(&self) -> Option<([usize; 3], [usize; 3])> {
        let (mut a, mut b) = ([usize::MAX; 3], [0; 3]);
        for (i, _) in self.cases.iter().enumerate().filter(|c| *c.1 != 0) {
            let p = self.p(i);
            (0..3).for_each(|k| (a[k], b[k]) = (a[k].min(p[k]), b[k].max(p[k])));
        }
        (a[0] != usize::MAX).then_some((a, b))
    }
    /// Combien de cubes de chaque corps, et de chaque etape.
    pub fn compte(&self) -> BTreeMap<(u8, u8), u32> {
        let mut m = BTreeMap::new();
        for (c, q) in self.cases.iter().zip(&self.quand).filter(|c| *c.0 != 0) {
            *m.entry((*q, *c)).or_default() += 1;
        }
        m
    }
    /// Ce que pese chaque matiere (kg), d'apres sa densite et la part de cube qu'elle remplit.
    pub fn masses(&self) -> BTreeMap<u8, f64> {
        let _e = Echelle::de(self.pas);
        let mut m: BTreeMap<u8, f64> = BTreeMap::new();
        for ((_, c), n) in self.compte() {
            let c = &self.corps[c as usize - 1];
            *m.entry(c.matiere).or_default() += n as f64 * c.volume() * cube().powi(3) * c.m().densite;
        }
        m
    }
    /// Ne garde que les corps dont il est fait.
    pub fn ranger(&mut self) {
        let mut neuf = [0u8; 256];
        let mut gardes = Vec::new();
        for c in &mut self.cases {
            let k = *c as usize;
            if k == 0 {
                continue;
            }
            if neuf[k] == 0 {
                gardes.push(self.corps[k - 1]);
                neuf[k] = gardes.len() as u8;
            }
            *c = neuf[k];
        }
        self.corps = gardes;
        for (c, q) in self.cases.iter().zip(&mut self.quand) {
            if *c == 0 {
                *q = 0;
            }
        }
        let bon = |m: &M3, d: &[usize; 3]| (0..3).all(|k| (m[k] as usize) * N < d[k]);
        let d = self.dims;
        self.liaisons.retain(|k, l| *l != Liaison::Soudee && k.1 < 6 && bon(&k.0, &d));
        self.gravures.retain(|k, _| bon(k, &d));
    }
    /// Le meme ouvrage sur un terrain d'une autre taille ; ce qui deborde se perd.
    pub fn retaille(&self, dims: [usize; 3]) -> Ouvrage {
        let mut o = Ouvrage::neuf(&self.nom, self.pas, dims);
        (o.corps, o.etapes, o.liaisons, o.gravures) = (self.corps.clone(), self.etapes.clone(), self.liaisons.clone(), self.gravures.clone());
        for i in 0..self.cases.len() {
            if let Some(j) = o.dedans(self.p(i).map(|x| x as i32)) {
                (o.cases[j], o.quand[j]) = (self.cases[i], self.quand[i]);
            }
        }
        o
    }

    // ---- Vers le noyau et le monde ----

    /// Combien de modules sur chaque axe.
    pub fn grille(&self) -> [usize; 3] {
        self.dims.map(|d| d.div_ceil(N))
    }
    /// Un module : la piece de seize cubes qui est la.
    pub fn module(&self, m: M3) -> Plan {
        let mut p = Plan { nom: self.nom.clone(), pas: self.pas.min(PAS), ..Default::default() };
        let mut vus = [0u8; 256];
        for (i, c) in p.cases.iter_mut().enumerate() {
            let q = place(i);
            let q: P3 = [0, 1, 2].map(|k| (m[k] as usize * N + q[k]) as i32);
            let Some(n) = self.dedans(q).map(|i| self.cases[i]).filter(|n| *n != 0) else { continue };
            if vus[n as usize] == 0 {
                if p.corps.len() >= CORPS_MAX {
                    continue;
                }
                p.corps.push(self.corps[n as usize - 1]);
                vus[n as usize] = p.corps.len() as u8;
            }
            *c = vus[n as usize];
        }
        for f in 0..6u8 {
            if let Some(l) = self.liaisons.get(&(m, f)) {
                p.liaisons[f as usize] = *l;
            }
        }
        p.gravure = self.gravures.get(&m).cloned();
        p
    }
    /// Ses modules pleins.
    pub fn modules(&self) -> Vec<(P3, Plan)> {
        let g = self.grille();
        let mut plein = vec![false; g.iter().product()];
        for (i, _) in self.cases.iter().enumerate().filter(|c| *c.1 != 0) {
            let p = self.p(i).map(|x| x / N);
            plein[p[0] + g[0] * (p[2] + g[2] * p[1])] = true;
        }
        let mut l = Vec::new();
        for y in 0..g[1] {
            for z in 0..g[2] {
                for x in 0..g[0] {
                    if plein[x + g[0] * (z + g[2] * y)] {
                        l.push(([x as i32, y as i32, z as i32], self.module([x as u8, y as u8, z as u8])));
                    }
                }
            }
        }
        l
    }
    /// Combien de cases du monde fait un cube, de cote ; None : ses cubes sont plus fins, ou ne tombent pas juste.
    pub fn agrandi(&self) -> Option<usize> {
        (self.pas >= PAS && self.pas % PAS == 0).then_some((self.pas / PAS) as usize)
    }
    /// Un gros ouvrage, en blocs du monde.
    pub fn en_blocs(&self) -> Result<Vec<(P3, Plan)>, &'static str> {
        let k = self.agrandi().ok_or("Ses cubes sont trop fins pour en faire des blocs.")?;
        if k == 1 {
            return Ok(self.modules());
        }
        let (a, b) = self.bornes().ok_or("Il n'y a rien à fabriquer.")?;
        let bloc = |x: usize| x * k / N;
        // Une dalle, une pente agrandies : ce qu'en devient chaque petit cube.
        let mut detail: std::collections::HashMap<(u8, u8), Vec<Option<(u8, u8)>>> = Default::default();
        let mut l: Vec<(P3, Plan)> = Vec::new();
        for y in bloc(a[1])..=((b[1] + 1) * k - 1) / N {
            for z in bloc(a[2])..=((b[2] + 1) * k - 1) / N {
                for x in bloc(a[0])..=((b[0] + 1) * k - 1) / N {
                    let b = [x, y, z];
                    let mut p = Plan::nouveau(&self.nom);
                    let mut vus = [0u8; 256];
                    for i in 0..CASES {
                        let c = place(i);
                        let q: P3 = [0, 1, 2].map(|d| ((b[d] * N + c[d]) / k) as i32);
                        let Some(n) = self.dedans(q).map(|i| self.cases[i]).filter(|n| *n != 0) else { continue };
                        let x = self.corps[n as usize - 1];
                        if !x.entier() {
                            let l = detail.entry(x.taille).or_insert_with(|| crate::taille::agrandie(x.taille, k));
                            let s: [usize; 3] = std::array::from_fn(|d| (b[d] * N + c[d]) % k);
                            if let Some(n) = l[s[0] + k * s[2] + k * k * s[1]].and_then(|t| p.numero(x.en(t))) {
                                p.cases[i] = n;
                            }
                            continue;
                        }
                        if vus[n as usize] == 0 {
                            if p.corps.len() >= CORPS_MAX {
                                continue;
                            }
                            p.corps.push(self.corps[n as usize - 1]);
                            vus[n as usize] = p.corps.len() as u8;
                        }
                        p.cases[i] = vus[n as usize];
                    }
                    if p.vide() {
                        continue;
                    }
                    if l.len() >= BLOCS_MAX {
                        return Err("C'est trop grand pour être posé d'un coup.");
                    }
                    // Une articulation est au bord d'un module : la ou ce bloc touche ce bord.
                    for ((m, f), li) in &self.liaisons {
                        let (axe, haut) = (*f as usize / 2, f % 2 == 0);
                        let large = N * k / N;
                        let dans = (0..3).all(|d| b[d] / large == m[d] as usize);
                        if dans && b[axe] % large == if haut { large - 1 } else { 0 } {
                            p.liaisons[*f as usize] = *li;
                        }
                    }
                    l.push(([x as i32, y as i32, z as i32], p));
                }
            }
        }
        Ok(l)
    }

    /// Tout l'ouvrage reduit a une piece de seize cubes : de quoi en faire une icone, ou le tenir a la main.
    pub fn en_petit(&self) -> Plan {
        let mut p = Plan::nouveau(&self.nom);
        self.reduire(N, &mut p.corps, &mut p.cases, CORPS_MAX);
        p
    }
    /// Le meme, avec au plus `n` cubes de cote : on ne voit pas la difference de loin.
    pub fn allege(&self, n: usize) -> Ouvrage {
        match self.bornes() {
            Some((a, b)) if (0..3).any(|k| b[k] - a[k] >= n) => {
                let mut o = Ouvrage::neuf(&self.nom, self.pas, [n; 3]);
                self.reduire(n, &mut o.corps, &mut o.cases, PALETTE_MAX);
                o
            }
            _ => self.clone(),
        }
    }
    fn reduire(&self, large: usize, corps: &mut Vec<Corps>, cases: &mut [u8], max: usize) {
        let Some((a, b)) = self.bornes() else { return };
        let cote = (0..3).map(|k| b[k] - a[k] + 1).max().unwrap_or(1) as f64;
        // Assis au sol, au milieu.
        let marge: [f64; 3] = std::array::from_fn(|k| if k == 1 { 0.0 } else { (cote - (b[k] - a[k] + 1) as f64) / 2.0 });
        let taille = self.corps.iter().any(|c| !c.entier());
        let exact = cote as usize == large;
        let n = ((cote / large as f64).ceil() as usize).clamp(if taille && !exact { 3 } else { 1 }, 5);
        let mut vus = [0u8; 256];
        for i in 0..large * large * large {
            let c = [i % large, i / (large * large), i / large % large];
            let mut voix: BTreeMap<u8, usize> = BTreeMap::new();
            for s in 0..n * n * n {
                let e = [s % n, s / n % n, s / (n * n)];
                let v: [f64; 3] = std::array::from_fn(|k| (c[k] as f64 + (e[k] as f64 + 0.5) / n as f64) * cote / large as f64 - marge[k]);
                let q: P3 = std::array::from_fn(|k| a[k] as i32 + v[k].floor() as i32);
                if (0..3).all(|k| q[k] >= a[k] as i32 && q[k] <= b[k] as i32) {
                    let dans = |x: u8| exact || crate::taille::dedans(self.corps[x as usize - 1].taille, v.map(|x| x - x.floor()));
                    if let Some(v) = self.dedans(q).map(|i| self.cases[i]).filter(|v| *v != 0 && dans(*v)) {
                        *voix.entry(v).or_default() += 1;
                    }
                }
            }
            let Some((v, m)) = voix.into_iter().max_by_key(|x| x.1) else { continue };
            if m * 4 < n * n * n {
                continue;
            }
            if vus[v as usize] == 0 {
                let x = self.corps[v as usize - 1];
                let x = if exact { x } else { x.en((0, 0)) };
                vus[v as usize] = match corps.iter().position(|y| *y == x) {
                    Some(k) => k as u8 + 1,
                    None if corps.len() >= max => continue,
                    None => { corps.push(x); corps.len() as u8 }
                };
            }
            cases[i] = vus[v as usize];
        }
    }

    /// Une piece seule, en ouvrage.
    pub fn de_plan(p: &Plan) -> Ouvrage {
        Ouvrage::de_montage(&p.nom, &[([0; 3], p.clone(), 0)])
    }
    /// Des pieces assemblees, chacune a sa place et dans son sens. Chaque piece est une etape : c'est ainsi qu'on les monte.
    pub fn de_montage(nom: &str, l: &[(P3, Plan, u8)]) -> Ouvrage {
        let bas: P3 = std::array::from_fn(|k| l.iter().map(|p| p.0[k]).min().unwrap_or(0));
        let haut: P3 = std::array::from_fn(|k| l.iter().map(|p| p.0[k]).max().unwrap_or(0));
        let pas = l.first().map_or(PAS, |p| p.1.pas);
        let mut o = Ouvrage::neuf(nom, pas, std::array::from_fn(|k| ((haut[k] - bas[k] + 1) as usize * N).min(COTE_MAX)));
        let mut noms: Vec<String> = Vec::new();
        for (ou, p, t) in l {
            let e = noms.iter().position(|n| *n == p.nom).unwrap_or_else(|| {
                noms.push(p.nom.clone());
                noms.len() - 1
            }).min(ETAPES_MAX - 1) as u8;
            let (t, inv) = (tour(*t), inverse(&tour(*t)));
            let m: P3 = std::array::from_fn(|k| ou[k] - bas[k]);
            for i in 0..CASES {
                let c = place(i);
                let Some(mut x) = p.corps_de(crate::machine::vers_piece(&inv, c)).copied() else { continue };
                x.taille = crate::taille::apres(x.taille, |f| face_de(tourne_i(&t, FACES[f])));
                if x.forme == Forme::Massif {
                    // (Son axe tient sa nuance.)
                } else if x.forme == Forme::Aimant || x.axe != 0 {
                    x.axe = face_de(tourne_i(&t, FACES[x.axe as usize])) as u8;
                    // Le long d'un axe, l'un ou l'autre bout se valent, sauf pour un aimant et une bobine.
                    if matches!(x.forme, Forme::Coulisse | Forme::Perce) {
                        x.axe &= !1;
                    }
                } else {
                    x.axe = face_de(tourne_i(&t, FACES[0])) as u8;
                }
                if let (Some(j), Some(n)) = (o.dedans(std::array::from_fn(|k| m[k] * N as i32 + c[k] as i32)), o.numero(x)) {
                    (o.cases[j], o.quand[j]) = (n, e);
                }
            }
            let cle = m.map(|x| x as u8);
            for f in 0..6 {
                let li = p.liaisons[face_de(tourne_i(&inv, FACES[f]))];
                if li != Liaison::Soudee {
                    o.liaisons.insert((cle, f as u8), li);
                }
            }
            if let Some(g) = &p.gravure {
                o.gravures.insert(cle, g.clone());
            }
        }
        o.etapes = noms.into_iter().take(ETAPES_MAX).map(|nom| Etape { nom, note: String::new() }).collect();
        if o.etapes.is_empty() {
            o.etapes.push(Etape::default());
        }
        o
    }
    /// Les etapes toutes faites, quand on n'en a dit aucune : d'abord ce qui est en bas, une couche apres l'autre, au plus douze.
    pub fn par_couches(&mut self) {
        let Some((a, b)) = self.bornes() else { return };
        let n = (b[1] - a[1] + 1).min(12);
        let haut = (b[1] - a[1] + 1).div_ceil(n);
        self.etapes = (0..(b[1] - a[1] + 1).div_ceil(haut)).map(|k| Etape { nom: if haut == 1 { format!("Couche {}", k + 1) } else { format!("Couches {} à {}", k * haut + 1, ((k + 1) * haut).min(b[1] - a[1] + 1)) }, note: String::new() }).collect();
        for i in 0..self.cases.len() {
            if self.cases[i] != 0 {
                self.quand[i] = ((self.p(i)[1] - a[1]) / haut) as u8;
            }
        }
    }

    // ---- En octets ----

    pub fn ecrire(&self) -> Vec<u8> {
        let taille = self.corps.iter().any(|c| !c.entier());
        let mut v = vec![1 + taille as u8];
        let texte = |v: &mut Vec<u8>, t: &str, max: usize| {
            let t: String = t.chars().take(max).collect();
            v.extend((t.len() as u16).to_le_bytes());
            v.extend(t.as_bytes());
        };
        texte(&mut v, &self.nom, NOM_MAX);
        v.extend(self.pas.to_le_bytes());
        v.extend(self.dims.map(|d| d as u8));
        v.push(self.corps.len() as u8);
        for c in &self.corps {
            v.extend([c.matiere, FORMES.iter().position(|x| x.0 == c.forme).unwrap() as u8]);
            v.extend(c.mesure.to_le_bytes());
            v.push(c.axe);
            if taille {
                v.extend([c.taille.0, c.taille.1]);
            }
        }
        v.push(self.etapes.len() as u8);
        for e in &self.etapes {
            texte(&mut v, &e.nom, NOM_MAX);
            texte(&mut v, &e.note, NOTE_MAX);
        }
        v.extend((self.liaisons.len() as u16).to_le_bytes());
        for ((m, f), l) in &self.liaisons {
            v.extend(m);
            v.extend([*f, LIAISONS.iter().position(|x| x.0 == *l).unwrap() as u8]);
        }
        v.extend((self.gravures.len() as u16).to_le_bytes());
        for (m, g) in &self.gravures {
            v.extend(m);
            texte(&mut v, &g.circuit, CIRCUIT_MAX);
            texte(&mut v, &g.programme, PROGRAMME_MAX);
        }
        // Les cubes : des suites de pareils.
        for l in [&self.cases, &self.quand] {
            let mut i = 0;
            while i < l.len() {
                let n = l[i..].iter().take_while(|c| **c == l[i]).count();
                let mut r = n;
                loop {
                    v.push((r & 127) as u8 | if r > 127 { 128 } else { 0 });
                    r >>= 7;
                    if r == 0 {
                        break;
                    }
                }
                v.push(l[i]);
                i += n;
            }
        }
        let mut o = (v.len() as u32).to_le_bytes().to_vec();
        o.extend(paquet::serrer(&v));
        o
    }

    /// Relit un ouvrage ; None s'il est abime. Il vient aussi des joueurs : tout y est verifie.
    pub fn lire(o: &[u8]) -> Option<Ouvrage> {
        let n = u32::from_le_bytes(o.get(..4)?.try_into().ok()?) as usize;
        if n > 8 << 20 || o.len() > OCTETS_MAX {
            return None;
        }
        let v = paquet::deplier(&o[4..], n)?;
        struct Lit<'a>(&'a [u8]);
        impl<'a> Lit<'a> {
            fn u8(&mut self) -> Option<u8> {
                let (a, b) = self.0.split_first()?;
                self.0 = b;
                Some(*a)
            }
            fn n(&mut self, n: usize) -> Option<&'a [u8]> {
                if n > self.0.len() {
                    return None;
                }
                let (a, b) = self.0.split_at(n);
                self.0 = b;
                Some(a)
            }
            fn u16(&mut self) -> Option<usize> {
                Some(u16::from_le_bytes(self.n(2)?.try_into().ok()?) as usize)
            }
            fn texte(&mut self, max: usize, lignes: bool) -> Option<String> {
                let n = self.u16()?;
                let t = std::str::from_utf8(self.n(n)?).ok()?;
                (t.chars().count() <= max && t.chars().all(|c| !c.is_control() || lignes && c == '\n')).then(|| t.to_string())
            }
        }
        let mut l = Lit(&v);
        let version = l.u8().filter(|v| (1..=2).contains(v))?;
        let nom = l.texte(NOM_MAX, false)?;
        let pas = u32::from_le_bytes(l.n(4)?.try_into().ok()?);
        if !pas_permis(pas) {
            return None;
        }
        let dims = [l.u8()?, l.u8()?, l.u8()?].map(|d| d as usize);
        if dims.iter().any(|d| *d == 0 || *d > COTE_MAX) {
            return None;
        }
        let mut o = Ouvrage::neuf(&nom, pas, dims);
        for _ in 0..l.u8().filter(|n| *n as usize <= PALETTE_MAX)? {
            let matiere = l.u8()?;
            let forme = FORMES.get(l.u8()? as usize)?.0;
            let mesure = l.u16()? as u16;
            let axe = l.u8()?;
            let taille = if version == 2 { (l.u8()?, l.u8()?) } else { (0, 0) };
            o.corps.push(Some(Corps { matiere, forme, mesure, axe, taille }).filter(Corps::permis)?);
        }
        let n = l.u8().filter(|n| (1..=ETAPES_MAX).contains(&(*n as usize)))?;
        o.etapes = (0..n).map(|_| Some(Etape { nom: l.texte(NOM_MAX, false)?, note: l.texte(NOTE_MAX, true)? })).collect::<Option<_>>()?;
        let g = o.grille();
        let module = |l: &mut Lit| -> Option<M3> {
            let m: M3 = l.n(3)?.try_into().ok()?;
            (0..3).all(|k| (m[k] as usize) < g[k]).then_some(m)
        };
        for _ in 0..l.u16()? {
            let m = module(&mut l)?;
            let f = l.u8().filter(|f| *f < 6)?;
            o.liaisons.insert((m, f), LIAISONS.get(l.u8()? as usize)?.0);
        }
        for _ in 0..l.u16()? {
            let m = module(&mut l)?;
            o.gravures.insert(m, Gravure { circuit: l.texte(CIRCUIT_MAX, true)?, programme: l.texte(PROGRAMME_MAX, true)? });
        }
        let total = o.cases.len();
        for (k, max) in [(0, o.corps.len()), (1, o.etapes.len() - 1)] {
            let mut c = Vec::with_capacity(total);
            while c.len() < total {
                let (mut n, mut d) = (0usize, 0);
                loop {
                    let b = l.u8()?;
                    n |= ((b & 127) as usize) << d;
                    d += 7;
                    if b & 128 == 0 {
                        break;
                    }
                    if d > 21 {
                        return None;
                    }
                }
                let x = l.u8()?;
                if n == 0 || c.len() + n > total || x as usize > max {
                    return None;
                }
                c.resize(c.len() + n, x);
            }
            if k == 0 { o.cases = c } else { o.quand = c }
        }
        l.0.is_empty().then_some(o)
    }
    pub fn cle(&self) -> u64 {
        cle_de(&self.ecrire())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::exemples;

    #[test]
    fn un_ouvrage_se_coupe_et_se_relit() {
        // Une charrette entiere, puis ses modules : les memes pieces, tournees comme elles etaient.
        let l = exemples::charrette(4, exemples::roue());
        let o = Ouvrage::de_montage("Charrette", &l);
        assert_eq!(o.modules().len(), l.len());
        let masse = |p: &Plan| crate::analyse::Analyse::de(p).unwrap().masse;
        let (a, b): (f64, f64) = (l.iter().map(|p| masse(&p.1)).sum(), o.modules().iter().map(|p| masse(&p.1)).sum());
        assert!((a / b - 1.0).abs() < 1e-9, "{a} {b}");
        let c: f64 = o.masses().values().sum();
        assert!((a / c - 1.0).abs() < 1e-9, "{a} {c}");
        let e = o.ecrire();
        println!("{} octets", e.len());
        assert!(e.len() < 6000);
        assert_eq!(Ouvrage::lire(&e).unwrap(), o);
        // Abime, il se refuse, ou se lit autrement : jamais de panique.
        for k in 0..e.len().min(1500) {
            assert!(Ouvrage::lire(&e[..k]).is_none());
            let mut x = e.clone();
            x[k] ^= 0x5a;
            let _ = Ouvrage::lire(&x).map(|o| o.modules().len());
        }
    }

    #[test]
    fn de_gros_cubes_font_des_blocs() {
        let fer = Corps::massif(crate::matieres::rang("fer").unwrap());
        for (pas, blocs) in [(PAS, 1), (125_000_000, 8), (1_000_000_000, 4096)] {
            let mut o = Ouvrage::neuf("cube", pas, [16; 3]);
            o.remplir(fer, 0, |_| true);
            o.liaisons.insert(([0; 3], 2), Liaison::Pivot);
            let l = o.en_blocs().unwrap();
            assert_eq!(l.len(), blocs);
            let haut = l.iter().map(|p| p.0[1]).max().unwrap();
            assert!(l.iter().all(|p| (p.1.liaisons[2] == Liaison::Pivot) == (p.0[1] == haut)));
            let v: usize = l.iter().map(|p| p.1.cases.iter().filter(|c| **c != 0).count()).sum();
            assert_eq!(v, 4096 * (pas / PAS).pow(3) as usize);
        }
        assert!(Ouvrage::neuf("fin", 1_000_000, [16; 3]).en_blocs().is_err());
    }
}
