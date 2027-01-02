//! Le temps du monde (`shared::temps`, `docs/plan-temps.md`).
//!
//! - Le monde a un **age** : les secondes qu'il a vecues. Il en vit une par vraie seconde a l'echelle ×1, et d'un coup celles
//!   qu'une nuit dormie, une commande ou une partie fermee font passer.
//! - Chaque colonne de terrain, chaque four, chaque ruche se souvient de l'age qu'il avait la derniere fois qu'on l'a vu : ce
//!   qu'on retrouve apres une absence a vecu tout ce temps.
//! - Ce qui pousse au hasard (`random_ticks`) se tire selon sa vraie duree : `arrive` et `crans`.
//!
//! Tout se garde a cote du monde, dans `temps_d<monde>.bin`.
use super::*;
use crate::sim::ticks_randomly;
use shared::blocks::B;
use serde::{Deserialize, Serialize};
use shared::temps::{self as vrai, COUP, JOUR};
use shared::usa::dits::dit;

/// Un jour du monde a 24 000 grains, comme les ticks du jour de Minecraft : l'unite des horaires, de la meteo, du marchand.
pub(crate) const GRAIN: f64 = JOUR / 24_000.0;

/// Ce que la partie sait de son temps.
#[derive(Default)]
pub(crate) struct Temps {
    /// Les secondes vecues, et celles que ce tick a ajoutees.
    pub age: f64,
    pub pas: f64,
    /// L'horloge neutre (celle du Japon, en jours) a la fin du dernier tick : ce qui la fait sauter fait vivre le monde.
    horloge: Option<f64>,
    /// Ce qu'un tirage au hasard represente de secondes, pour le bloc qu'on est en train de tirer.
    pub hasard: Option<f64>,
}

/// Ce qu'un monde se rappelle.
#[derive(Default, Clone, Serialize, Deserialize)]
pub struct Memoire {
    /// L'age du monde quand ceci fut ecrit, et la vraie heure (secondes depuis 1970).
    pub age: f64,
    pub ecrit: f64,
    /// L'age ou chaque colonne a vecu pour la derniere fois.
    pub vues: Vec<((i32, i32), f64)>,
    /// Les fours, les alambics, les ruches : l'age de leur derniere seconde de travail, et combien ils avaient a cuire.
    pub postes: Vec<([i32; 3], f64, u8)>,
    /// Ce qui eclot : l'age ou il fut pondu.
    pub pontes: Vec<([i32; 3], f64)>,
}

/// La meme, en jeu.
#[derive(Default)]
pub struct Vecu {
    pub vues: rustc_hash::FxHashMap<(i32, i32), f64>,
    pub postes: HashMap<[i32; 3], (f64, u8)>,
    pub pontes: HashMap<[i32; 3], f64>,
    /// Les colonnes retrouvees qui ont encore a vivre leur absence : combien, et depuis quel tick on les a sous les yeux.
    pub retards: HashMap<(i32, i32), (f64, u64)>,
}

fn fichier(dir: &std::path::Path, dim: Terre) -> PathBuf {
    dir.join(format!("temps_d{dim}.bin"))
}

/// Ce que le monde `dim` se rappelle, lu de son fichier.
pub(crate) fn lire(dir: &std::path::Path, dim: Terre) -> Option<Memoire> {
    match disque::lire(&fichier(dir, dim), |d| bincode::deserialize::<Memoire>(d).ok()) {
        disque::Lu::Bon(m) => Some(m),
        _ => None,
    }
}

impl Vecu {
    pub fn de(m: &Memoire) -> Vecu {
        Vecu {
            vues: m.vues.iter().copied().collect(),
            postes: m.postes.iter().map(|(p, a, n)| (*p, (*a, *n))).collect(),
            pontes: m.pontes.iter().copied().collect(),
            retards: Default::default(),
        }
    }
}

/// La vraie heure, en secondes depuis 1970.
fn maintenant() -> f64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0.0, |d| d.as_secs_f64())
}

/// Une partie fermee ne vit pas plus que cela d'un coup : une montre deregle ne fait pas vieillir un monde d'un siecle.
const ABSENCE: f64 = 5.0 * vrai::AN;
/// Un trou plus long que tant de tirages ordinaires est une absence.
const TROU: f64 = 2.0;
/// Les colonnes qui rattrapent leur absence par tick, et le temps qu'on leur laisse pour etre lues du disque en entier.
const RATTRAPE: usize = 2;
const LIRE: u64 = 3 * TPS as u64;
/// La foudre d'un orage frappait a ce rythme quand un jour durait dix minutes ; au temps reel, un eclair par kilometre carre toutes
/// les trois minutes. Au-dela du double, on ne s'entendrait plus.
pub(crate) const FOUDRE: f64 = 144.0;
/// Une colonne ou il pleut est tiree une fois tous les seize ticks, parmi deux cent cinquante-six.
const CIEL: f64 = 16.0 * 256.0 / TPS as f64;

impl Server {
    /// Combien de secondes du monde passent en une vraie seconde (la regle `echelle_du_temps`).
    pub(crate) fn echelle(&self) -> f64 {
        self.game.echelle()
    }

    fn horloge_neutre(&self) -> f64 {
        let (t, d) = self.heure_en(JAPON, self.dim);
        d as f64 + t
    }

    /// Le temps d'un tick passe : le soleil avance, le monde vieillit. Une horloge qui a saute depuis (une nuit dormie, `/heure
    /// ajouter`) le fait vieillir d'autant ; celle qu'on recule ne rajeunit rien.
    pub(crate) fn avancer_le_temps(&mut self) {
        let avant = self.horloge_neutre();
        let mut pas = 0.0;
        if !self.frozen {
            pas = DT * self.echelle();
            let saut = self.temps.horloge.map_or(0.0, |h| avant - h);
            // La regle cycle_du_jour arrete le soleil, pas la vie.
            if self.game.on(shared::gamerules::ADVANCE_TIME) {
                self.avancer_l_horloge(pas / JOUR);
            }
            if saut > 1e-9 {
                pas += saut * JOUR;
            }
        }
        self.temps.age += pas;
        self.temps.pas = pas;
        self.temps.horloge = Some(self.horloge_neutre());
    }

    /// L'hote ou un operateur choisit l'allure du temps ; tout le monde le sait. Faux s'il n'en a pas le droit.
    pub(crate) fn choisir_l_echelle(&mut self, id: u32, c: i32) -> bool {
        if !self.is_host(id) && !self.is_op(id) {
            return false;
        }
        let c = c.clamp(vrai::REEL, vrai::PLUS_VITE);
        if self.game.get(shared::gamerules::ECHELLE_DU_TEMPS) != c && self.game.set(shared::gamerules::ECHELLE_DU_TEMPS, &vrai::nombre(c)).is_ok() {
            self.game_rules_changed();
            self.dire_l_heure();
        }
        self.announce(&dit("Échelle du temps : {}. Un jour dure {}.", &[&vrai::ecrire(c), &vrai::jour_dure(c)]), shared::proto::chat::INFO);
        true
    }

    /// Pour les essais : le monde vit `s` secondes d'un coup.
    #[cfg(test)]
    pub(crate) fn ecouler(&mut self, s: f64) {
        self.temps.age += s;
        self.temps.pas = s;
    }

    /// Pour les essais : `n` ticks, ou l'on ne fait que `f`.
    #[cfg(test)]
    pub(crate) fn vivre(&mut self, n: usize, mut f: impl FnMut(&mut Server)) {
        for _ in 0..n {
            self.ecouler(DT * self.echelle());
            f(self);
        }
    }

    fn avancer_l_horloge(&mut self, jours: f64) {
        let t = self.time + jours;
        self.day += t.floor() as u64;
        self.time = t.fract();
    }

    /// La partie s'ouvre : elle retrouve son age, et vit ce qui a passe pendant qu'elle etait fermee, au temps reel.
    pub(crate) fn reprendre_le_temps(&mut self, m: Option<Memoire>) {
        let Some(m) = m else {
            // Un monde neuf, ou d'avant tout ceci : son age est son horloge.
            self.temps.age = self.horloge_neutre() * JOUR;
            return;
        };
        self.temps.age = m.age;
        let absence = (maintenant() - m.ecrit).clamp(0.0, ABSENCE);
        if m.ecrit > 0.0 && self.game.on(shared::gamerules::VIE_HORS_JEU) {
            self.temps.age += absence;
            if self.game.on(shared::gamerules::ADVANCE_TIME) {
                self.avancer_l_horloge(absence / JOUR);
            }
        }
    }

    /// Ce que le monde actif se rappellera.
    pub(crate) fn garder_le_temps(&mut self) {
        let Some(dir) = self.world.dir.clone() else { return };
        // Ce qui s'eteint, se casse, eclot ne se garde pas.
        let w = &mut self.world;
        w.vecu.postes.retain(|p, _| w.furnaces.contains_key(p) || w.brewers.contains_key(p) || w.irori.contains_key(p) || w.hives.contains_key(p));
        let v = &self.world.vecu;
        let m = Memoire {
            age: self.temps.age,
            ecrit: maintenant(),
            vues: v.vues.iter().map(|(k, a)| (*k, a - v.retards.get(k).map_or(0.0, |r| r.0))).collect(),
            postes: v.postes.iter().map(|(p, (a, n))| (*p, *a, *n)).collect(),
            pontes: v.pontes.iter().map(|(p, a)| (*p, *a)).collect(),
        };
        if let Ok(d) = bincode::serialize(&m) {
            disque::ecrire_en_gardant_plus_tard(fichier(&dir, self.dim), d);
        }
    }

    // ------------------------------------------------------------ les rythmes

    /// Combien de fois `duree` s'est ecoulee pendant ce tick : zero presque toujours au temps reel, plusieurs quand on presse le
    /// monde ou qu'une nuit passe.
    pub(crate) fn battements(&self, duree: f64) -> u64 {
        let (a, b) = (self.temps.age - self.temps.pas, self.temps.age);
        ((b / duree).floor() - (a / duree).floor()).max(0.0) as u64
    }

    /// Les secondes que ce poste (un four, un alambic, une ruche) a vecues depuis la derniere fois. Rien la premiere fois.
    pub(crate) fn poste_vit(&mut self, p: [i32; 3]) -> f64 {
        let (age, pas) = (self.temps.age, self.temps.pas);
        let e = self.world.vecu.postes.entry(p).or_insert((age - pas, 0));
        (age - std::mem::replace(&mut e.0, age)).max(0.0)
    }

    /// Combien de ticks du serveur font `duree` secondes du monde.
    pub(crate) fn en_ticks(&self, duree: f64) -> u64 {
        ((duree / self.echelle() / DT).round() as u64).max(1)
    }

    /// Un œuf, un frai : les secondes depuis qu'il est la.
    pub(crate) fn couve(&mut self, p: [i32; 3]) -> f64 {
        let age = self.temps.age;
        age - *self.world.vecu.pontes.entry(p).or_insert(age)
    }

    // ------------------------------------------------------------ le hasard

    /// Ce que represente un tirage : le temps moyen entre deux, a l'echelle de la partie.
    pub(crate) fn hasard(&self) -> f64 {
        self.temps.hasard.unwrap_or(COUP * self.echelle())
    }

    /// Une chose qui met `duree` en moyenne est-elle arrivee depuis le dernier tirage ?
    pub(crate) fn arrive(&mut self, duree: f64) -> bool {
        self.rng.d() < vrai::chance(self.hasard(), duree)
    }

    /// La meme, pour ce qui ne se tire pas bloc a bloc : `pas` secondes ont passe.
    pub(crate) fn arrive_en(&mut self, pas: f64, duree: f64) -> bool {
        self.rng.d() < vrai::chance(pas, duree)
    }

    /// Une plante de saison qu'aucune loi du vivant ne suit : combien de stades elle a pris. `growth_chance` vaut un tiers dans une
    /// bonne terre arrosee.
    pub(crate) fn stades(&mut self, p: [i32; 3], b: B) -> u32 {
        let g = 3.0 * self.growth_chance(p, b);
        if g <= 0.0 { 0 } else { self.crans(vrai::STADE / g, 9) }
    }

    /// Combien de fois elle est arrivee, `max` au plus (loi de Poisson).
    pub(crate) fn crans(&mut self, duree: f64, max: u32) -> u32 {
        let mut reste = self.hasard() / duree.max(1e-9);
        let mut n = 0;
        while n < max {
            reste += self.rng.d().max(1e-300).ln();
            if reste < 0.0 {
                break;
            }
            n += 1;
        }
        n
    }

    /// Joue `f` comme si le temps passait `v` fois plus vite pour ce bloc (son climat, son engrais).
    pub(crate) fn au_rythme<T>(&mut self, v: f64, f: impl FnOnce(&mut Server) -> T) -> T {
        let avant = self.temps.hasard;
        self.temps.hasard = Some(self.hasard() * v);
        let r = f(self);
        self.temps.hasard = avant;
        r
    }

    // ------------------------------------------------------------ les absences

    /// Cette colonne vit : si on ne l'avait pas vue depuis longtemps, elle a une absence a rattraper.
    pub(crate) fn colonne_vit(&mut self, k: (i32, i32)) {
        let age = self.temps.age;
        let trou = TROU * COUP * self.echelle();
        if let Some(vue) = self.world.vecu.vues.insert(k, age) {
            if age - vue > trou {
                let tick = self.tick;
                self.world.vecu.retards.entry(k).or_insert((0.0, tick)).0 += age - vue;
            }
        }
    }

    /// Les colonnes retrouvees vivent leur absence, deux par tick : chaque plante, chaque cristal, chaque œuf un tirage qui vaut
    /// tout ce temps.
    pub(crate) fn rattraper_les_absences(&mut self) {
        if self.world.vecu.retards.is_empty() {
            return;
        }
        let tick = self.tick;
        let mut dues: Vec<((i32, i32), f64)> = Vec::new();
        for (k, (absence, depuis)) in &self.world.vecu.retards {
            if dues.len() < RATTRAPE && tick >= depuis + LIRE && self.world.chunks.contains_key(k) {
                dues.push((*k, *absence));
            }
        }
        for (k, absence) in dues {
            self.world.vecu.retards.remove(&k);
            self.vivre_une_absence(k, absence);
        }
    }

    pub(crate) fn vivre_une_absence(&mut self, k: (i32, i32), absence: f64) {
        let mut cases = Vec::new();
        if let Some(sc) = self.world.chunks.get(&k) {
            for cy in sc.c.cubes() {
                if !sc.c.b.may_hold((cy - sc.c.bas) as usize, |b| ticks_randomly(b) || b == WATER) {
                    continue;
                }
                for n in 0..4096i32 {
                    let (x, y, z) = (n & 15, cy * 16 + (n >> 8), n >> 4 & 15);
                    if let Some((b, m)) = sc.c.at(x as usize, y, z as usize) {
                        if ticks_randomly(b) && murit(b) || blocks::is_kelp(b, m) {
                            cases.push([k.0 * 16 + x, y, k.1 * 16 + z]);
                        }
                    }
                }
            }
        }
        let avant = self.temps.hasard.replace(absence);
        for p in cases {
            self.random_tick(p);
        }
        for n in 0..256 {
            self.ciel_passe(k.0 * 16 + (n & 15), k.1 * 16 + (n >> 4), absence);
        }
        self.temps.hasard = avant;
    }

    /// Une dose d'engrais. Il ne fait plus surgir un arbre : ce qui a sa vraie duree y gagne dix jours de pousse, et un champ en est nourri.
    /// Sur la vraie terre, rien d'autre : ni haute herbe, ni tapis de mousse, ni champignon geant ne naissent d'une poignee de poudre. (A Yomi, et
    /// la ou le vrai vivant est eteint, tout repond comme avant.)
    pub(crate) fn engraisser(&mut self, p: [i32; 3], b: B, m: u8) -> bool {
        let vrai = self.vraie_terre();
        if vrai && crate::terroir::culture_de(b).is_some() {
            return self.terre_refuse(p, b).is_none() && self.engrais_vivant([p[0], p[1] - 1, p[2]]);
        }
        let de_saison = match b {
            blocks::WHEAT | blocks::CARROT | blocks::SOY | blocks::STEM | blocks::SUIKA_STEM => blocks::crop_stage(m) < blocks::CROP_RIPE,
            blocks::KABU => blocks::crop_stage(m) < blocks::KABU_RIPE,
            _ => shared::apport::agee(b) && m & 3 < shared::usa::plantes::MUR,
        };
        let suivie = shared::woods::is_sapling(b)
            || matches!(b, blocks::BAMBOO | blocks::TAKENOKO | blocks::HIRUGI_TSURI)
            || matches!(b, blocks::TEA | blocks::KOKEMOMO) && m < 3
            || b == blocks::KAKAO && shared::kakao::age(m) < shared::kakao::AGE_MAX
            || vrai && de_saison;
        if !suivie || self.terre_refuse(p, b).is_some() {
            return !vrai && self.fertilize(p, b, m);
        }
        let avant = self.temps.hasard.replace(vrai::DOSE);
        self.random_tick(p);
        self.temps.hasard = avant;
        true
    }

    /// La terre d'ici suit-elle les vraies lois du vivant ? (Yomi a les siennes.)
    pub(crate) fn vraie_terre(&self) -> bool {
        self.vrai_vivant() && !shared::terre::chaud(self.dim)
    }

    /// Ce que represente une colonne tiree sous le ciel (`tick_sky`).
    pub(crate) fn pas_du_ciel(&self) -> f64 {
        CIEL * self.echelle()
    }
}

/// Ce qui change avec le temps ; le reste des blocs tires au hasard (la lave, un feuillage sans fruit) ne fait que reagir.
fn murit(b: B) -> bool {
    if shared::woods::is_leaves(b) {
        return shared::woods::leaves_of(b).and_then(shared::usa::arbres::fruit).is_some();
    }
    !matches!(b, LAVA | blocks::ABYSS_PORTAL | blocks::KODAMA | shared::kanketsu::FUNKI)
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::blocks::{AIR, DIRT};
    use shared::gamerules as gr;
    use shared::items::{self, Stack};
    use shared::mobs as mk;

    /// Un monde au temps reel, sans personne, et une dalle de terre dans le ciel.
    fn reel() -> Server {
        let mut srv = Server::new(7, None);
        srv.game.set(gr::ECHELLE_DU_TEMPS, "1").unwrap();
        srv.world.ensure((0, 0));
        for x in 0..16 {
            for z in 0..16 {
                srv.world.set([x, 300, z], DIRT, 0);
                for y in 301..316 {
                    srv.world.set([x, y, z], AIR, 0);
                }
            }
        }
        srv.world.updates.clear();
        srv
    }

    fn quand(srv: &Server) -> f64 {
        srv.day as f64 + srv.time
    }

    /// Une partie neuve va au temps reel : une minute de jeu avance le soleil d'une minute ; ×4, de quatre.
    #[test]
    fn une_seconde_dure_une_seconde() {
        assert_eq!(gr::GameRules::default().echelle(), 1.0);
        let mut srv = reel();
        for (mot, e) in [("1", 1.0), ("1.5", 1.5), ("x4", 4.0), ("144", 144.0)] {
            srv.game.set(gr::ECHELLE_DU_TEMPS, mot).unwrap();
            let (t, a) = (quand(&srv), srv.temps.age);
            for _ in 0..1200 {
                srv.avancer_le_temps();
            }
            assert!(((quand(&srv) - t) * JOUR - 60.0 * e).abs() < 0.01, "×{mot} : {} s", (quand(&srv) - t) * JOUR);
            assert!((srv.temps.age - a - 60.0 * e).abs() < 0.01);
        }
        // Le soleil arrete, la vie continue.
        srv.game.0[gr::ADVANCE_TIME] = 0;
        let (t, a) = (quand(&srv), srv.temps.age);
        srv.avancer_le_temps();
        assert!(quand(&srv) == t && srv.temps.age > a);
    }

    /// Une nuit dormie compte pour tout le monde : l'age du monde saute avec l'horloge ; reculer l'heure ne rajeunit rien.
    #[test]
    fn un_saut_d_horloge_fait_vivre_le_monde() {
        let mut srv = reel();
        srv.avancer_le_temps();
        let a = srv.temps.age;
        srv.time += 0.25;
        srv.avancer_le_temps();
        assert!((srv.temps.age - a - 0.25 * JOUR).abs() < 1.0, "{}", srv.temps.age - a);
        assert_eq!(srv.battements(vrai::HEURE), 6);
        let a = srv.temps.age;
        srv.time -= 0.1;
        srv.avancer_le_temps();
        assert!(srv.temps.age - a < 1.0);
    }

    /// Le bambou fait son metre en trois jours : des tirages espaces du vrai temps ne le pressent pas, et l'echelle le presse.
    #[test]
    fn les_tirages_suivent_la_vraie_duree() {
        let mut srv = reel();
        let mesure = |srv: &mut Server| {
            let tirages = (40.0 * vrai::BAMBOU / srv.hasard()) as u32;
            (0..tirages).map(|_| srv.crans(vrai::BAMBOU, 99)).sum::<u32>()
        };
        let n = mesure(&mut srv);
        assert!((20..62).contains(&n), "{n} metres en quarante fois la duree d'un metre");
        srv.game.set(gr::ECHELLE_DU_TEMPS, "1440").unwrap();
        let n = mesure(&mut srv);
        assert!((20..62).contains(&n), "a ×1440 : {n}");
    }

    /// Une poignee d'engrais ne fait rien surgir de la vraie terre ; un champ la prend, et n'en est pas plus haut le soir.
    #[test]
    fn l_engrais_nourrit_et_ne_fait_rien_surgir() {
        let mut srv = reel();
        let (sol, p) = ([8, 300, 8], [8, 301, 8]);
        for (s, b) in [(blocks::GRASS, AIR), (blocks::MOSS, AIR), (DIRT, blocks::SHIITAKE), (blocks::GRASS, blocks::TALLGRASS)] {
            srv.world.set(sol, s, 0);
            srv.world.set(p, b, 0);
            let (ou, quoi) = if b == AIR { (sol, s) } else { (p, b) };
            assert!((0..20).all(|_| !srv.engraisser(ou, quoi, 0)), "{}", shared::items::name(quoi as shared::items::Id));
            assert!((0..16).all(|x| (0..16).all(|z| [x, z] == [8, 8] || srv.world.get([x, 301, z]) == Some((AIR, 0)))) && srv.world.get(p) == Some((b, 0)));
        }
        srv.world.set(sol, blocks::FARMLAND, 7);
        srv.world.set(p, blocks::WHEAT, blocks::crop_meta(0));
        let avant = srv.champ_mut(sol).sol.offre[0];
        assert!(srv.engraisser(p, blocks::WHEAT, blocks::crop_meta(0)));
        assert!(srv.champ_mut(sol).sol.offre[0] > avant + 5.0);
        assert_eq!(srv.world.get(p).map(|x| (x.0, blocks::crop_stage(x.1))), Some((blocks::WHEAT, 0)));
    }

    /// Un poisson a la friteuse prend son vrai temps ; ×2, deux fois moins.
    #[test]
    fn une_friture_prend_son_vrai_temps() {
        let friteuse = shared::apport::FRITEUSE;
        let duree = shared::ro::donne(friteuse, items::RAW_FISH).unwrap().2;
        assert!(duree >= 5.0 * vrai::MINUTE, "{duree} s");
        let mut ticks = Vec::new();
        for e in ["1", "2"] {
            let mut srv = reel();
            srv.game.set(gr::ECHELLE_DU_TEMPS, e).unwrap();
            let p = [8, 301, 8];
            srv.world.set(p, friteuse, 0);
            // (Son huile est deja chaude : l'echauffer prend un quart d'heure de plus.)
            srv.world.science.marches.insert(p, crate::fours::Marche::chaude(178.0));
            let f = srv.world.furnaces.entry(p).or_default();
            (f.input, f.fuel) = (Some(Stack::new(items::RAW_FISH, 1)), Some(Stack::new(items::COAL, 8)));
            let mut n = 0;
            while srv.world.furnaces[&p].output.is_none() && n < 200_000 {
                srv.vivre(1, |s| s.tick_furnaces());
                n += 1;
            }
            ticks.push(n as f64 * DT);
        }
        assert!((ticks[0] / duree - 1.0).abs() < 0.02, "{} s pour {duree}", ticks[0]);
        assert!((ticks[0] / ticks[1] - 2.0).abs() < 0.02, "{ticks:?}");
    }

    /// Un petit grandit a l'age de son espece, un mois d'absence compris ; nourri, il ne va pas plus vite.
    #[test]
    fn un_petit_grandit_a_son_age() {
        let mut srv = reel();
        srv.spawn_mob(mk::CHICKEN, Vec3::new(8.0, 301.0, 8.0), -mk::BABY_TIME, 4.0);
        srv.mobs[0].ferme = None;
        srv.vieillir();
        let enfance = vrai::enfance(mk::CHICKEN);
        assert!(enfance > 30.0 * JOUR);
        srv.ecouler(enfance / 2.0);
        srv.vieillir();
        assert!((srv.mobs[0].vie.du / mk::BABY_TIME - 0.5).abs() < 1e-6);
        let age = srv.mobs[0].age;
        srv.mobs[0].mange_et_grandit();
        assert_eq!(srv.mobs[0].age, age);
        // Sa vie se garde.
        let m = &srv.mobs[0];
        let (vie, repos) = portees::Vie::de(&m.vie.en_nombres(30.0), &[]);
        assert_eq!((vie.vu, repos), (Some(srv.temps.age), 30.0));
    }

    /// La partie fermee, le monde vit au temps reel, si la regle le veut.
    #[test]
    fn une_partie_fermee_vieillit() {
        for (regle, jours) in [(1, 3.0), (0, 0.0)] {
            let mut srv = reel();
            srv.game.0[gr::VIE_HORS_JEU] = regle;
            let t = quand(&srv);
            srv.reprendre_le_temps(Some(Memoire { age: 1000.0, ecrit: maintenant() - 3.0 * JOUR, ..Default::default() }));
            assert!((quand(&srv) - t - jours).abs() < 0.001 && (srv.temps.age - 1000.0 - jours * JOUR).abs() < 60.0);
        }
    }

    /// Seul l'hote (ou un operateur) choisit l'echelle, et chacun l'apprend.
    #[test]
    fn l_hote_choisit_l_echelle() {
        let mut srv = reel();
        let (tx, rx) = std::sync::mpsc::channel();
        let mut c = Client::new(tx, [8.0, 301.0, 8.0]);
        c.ready = true;
        srv.clients.insert(1, c);
        let droit = srv.is_host(1) || srv.is_op(1);
        srv.on_msg(1, ClientMsg::SetEchelle(400));
        assert_eq!(srv.echelle(), if droit { 4.0 } else { 1.0 });
        assert_eq!(rx.try_iter().any(|m| matches!(m, ServerMsg::Time { echelle, .. } if echelle == 4.0)), droit);
    }
}
