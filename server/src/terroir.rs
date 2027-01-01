//! La vraie terre des champs (fiche S8 du plan scientifique) : chaque case labouree a son metre carre de sol, avec son eau,
//! son azote et son humus, et chaque culture y pousse selon le vrai climat du lieu et les lois de `science::vivant`.
//!
//! - Une culture n'avance plus « une chance sur sept par tick » : elle vit ses journees. Le jeu compte le temps avec
//!   l'horloge du monde (`jour + heure`), comme les meules (`fromage`) : un champ loin de tout joueur a pousse quand on
//!   revient. Un jour de jeu (dix minutes) vaut un jour de plante.
//! - Le climat vient de `planete::air` sur la Terre (les normales ERA5 du lieu et du mois), et du climat du pays ailleurs.
//! - La terre garde ce qu'on lui donne et ce que la plante lui prend : semer deux fois le meme ble l'epuise, le fumier et la
//!   legumineuse la refont. Recolter emporte l'azote du grain ; la paille laissee le rend.
//!
//! Chaque monde garde ses champs dans un petit fichier a cote du sien, une ligne par case.
use super::*;
use shared::blocks::B;
use shared::science::vivant::{
    ciel::Jour,
    cultures,
    plante::{self, Frein, Plante},
    sol::{self, Sol, FOND},
};
use std::path::Path;

/// Ce que le serveur garde d'une case cultivee.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Champ {
    pub sol: Sol,
    /// La plante qui y est, s'il y en a une.
    pub plante: Option<Plante>,
    /// L'heure du monde (en jours) de la derniere mise a jour.
    pub depuis: f64,
}

/// Les champs d'un monde, par case (celle de la terre, sous la plante).
pub(crate) type Champs = HashMap<[i32; 3], Champ>;

/// Au-dela de tant de jours sans visite, on ne rattrape pas jour par jour : on en fait des pas plus larges.
const RATTRAPE: f64 = 400.0;

/// Le moins que pese un fruit de courge ou de pasteque (kg) : en dessous, il avorte.
const FRUIT: f64 = 0.3;

fn fichier(dir: &Path, dim: shared::terre::Terre) -> std::path::PathBuf {
    dir.join(format!("champs_d{dim}.txt"))
}

/// Les nombres d'une ligne du fichier : la case, l'heure, le sol, puis la plante s'il y en a une.
fn en_nombres(p: [i32; 3], c: &Champ) -> Vec<f64> {
    let s = &c.sol;
    let mut v = vec![
        p[0] as f64, p[1] as f64, p[2] as f64, c.depuis, s.sorte as f64, s.eau, s.sec, s.offre[0], s.offre[1], s.offre[2], s.reserve[0], s.reserve[1], s.humus, s.frais, s.frais_n, s.ph,
    ];
    if let Some(q) = &c.plante {
        v.extend([q.culture as f64, q.age, q.stade, q.hiver, q.feuilles, q.tiges, q.recolte, q.tombe, q.racines, q.porte[0], q.porte[1], q.porte[2], q.fixe, q.bu]);
        v.extend(q.freine);
        v.push(q.morte.map_or(-1.0, |f| plante::FREINS.iter().position(|x| *x == f).unwrap_or(0) as f64));
    }
    v
}

fn de_nombres(n: &[f64]) -> Option<([i32; 3], Champ)> {
    if n.len() != 16 && n.len() != 16 + 25 {
        return None;
    }
    let sol = Sol {
        sorte: *n.get(4)? as u8 % sol::TEXTURES.len() as u8,
        eau: n[5],
        sec: n[6],
        offre: [n[7], n[8], n[9]],
        reserve: [n[10], n[11]],
        humus: n[12],
        frais: n[13],
        frais_n: n[14],
        ph: n[15],
    };
    let plante = (n.len() > 16).then(|| Plante {
        culture: (n[16] as usize % cultures::CULTURES.len()) as u8,
        age: n[17],
        stade: n[18],
        hiver: n[19],
        feuilles: n[20],
        tiges: n[21],
        recolte: n[22],
        tombe: n[23],
        racines: n[24],
        porte: [n[25], n[26], n[27]],
        fixe: n[28],
        bu: n[29],
        freine: std::array::from_fn(|k| n[30 + k]),
        morte: (n[40] >= 0.0).then(|| plante::FREINS[(n[40] as usize).min(9)]),
    });
    Some(([n[0] as i32, n[1] as i32, n[2] as i32], Champ { sol, plante, depuis: n[3] }))
}

/// Les champs d'un monde, lus de son fichier.
pub(crate) fn lire(dir: &Path, dim: shared::terre::Terre) -> Champs {
    let lu = crate::disque::lire(&fichier(dir, dim), |octets| {
        let texte = std::str::from_utf8(octets).ok()?;
        let mut v = Champs::new();
        for l in texte.lines().filter(|l| !l.trim().is_empty()) {
            let n: Vec<f64> = l.split_whitespace().map(|x| x.parse().ok()).collect::<Option<_>>()?;
            let (p, c) = de_nombres(&n)?;
            v.insert(p, c);
        }
        Some(v)
    });
    match lu {
        crate::disque::Lu::Bon(v) => v,
        _ => Champs::new(),
    }
}

/// Ecrit les champs d'un monde (rien s'il n'en a jamais eu).
pub(crate) fn ecrire(dir: &Path, dim: shared::terre::Terre, champs: &Champs) {
    let chemin = fichier(dir, dim);
    if champs.is_empty() && !chemin.exists() {
        return;
    }
    let mut l: Vec<_> = champs.iter().collect();
    l.sort_by_key(|x| *x.0);
    let texte: String = l.iter().map(|(p, c)| en_nombres(**p, c).iter().map(|x| format!("{x} ")).collect::<String>().trim_end().to_string() + "\n").collect();
    crate::disque::ecrire_en_gardant_plus_tard(chemin, texte.into_bytes());
}

/// La culture du noyau que ce bloc represente, s'il en est une.
pub(crate) fn culture_de(b: B) -> Option<u8> {
    if !shared::vivant_jeu::suivie(b) {
        return None;
    }
    cultures::culture(shared::vivant_jeu::mot_de_culture(b)?)
}

impl Server {
    /// L'heure du monde, en jours (l'horloge que les champs suivent).
    pub(crate) fn horloge_jours(&self) -> f64 {
        // (`world.day` n'est qu'une copie, faite a la sauvegarde : l'heure qui passe est celle du serveur.)
        self.day as f64 + self.time
    }

    /// La journee qu'il fait sur cette case aujourd'hui.
    pub(crate) fn journee_de(&self, p: [i32; 3]) -> (Jour, f64) {
        self.journee_le(p, self.day)
    }

    /// La journee qu'il fait sur cette case le jour `jour` du monde : le vrai climat du lieu et du mois.
    pub(crate) fn journee_le(&self, p: [i32; 3], jour_monde: u64) -> (Jour, f64) {
        let (lat, altitude, n) = self.normales_le(p, jour_monde);
        let jd = shared::planete::astres::instant(jour_monde, 0.5);
        let jour = shared::planete::air::annee(jd) * 365.0;
        // La pluie du jour : ce que le mois en donne, reparti sur les jours ou il pleut (un sur trois s'il pleut un jour
        // sur trois), et toute la pluie de ces jours-la.
        let mouille = (n.mouille as f64 / 100.0).clamp(0.02, 1.0);
        let tous = (1.0 / mouille).round().max(1.0);
        let pluie = if (jour_monde as f64).rem_euclid(tous) < 1.0 { n.pluie as f64 * tous } else { 0.0 };
        let t = n.degres as f64 - shared::planete::air::GRADIENT as f64 * altitude;
        let j = Jour::du_lieu(lat, jour, t, n.ecart as f64, n.nuages as f64 / 100.0, n.humide as f64 / 100.0, n.force as f64, pluie, altitude);
        let et0 = j.et0(lat, jour, altitude);
        (j, et0)
    }

    /// Le meme climat, tel que ce trimestre-la le fait : les annees ne se valent pas. Le tirage est le meme pour toute une
    /// region (un demi-million de blocs) : la pluie d'une annee varie d'environ un sixieme, un trimestre est plus chaud ou plus
    /// froid d'un degre, et plus il pleut, plus il fait gris, comme sous un climat tempere. (L'annee precise est inventee ; sa
    /// variation, non.)
    pub(crate) fn normales_le(&self, p: [i32; 3], jour_monde: u64) -> (f64, f64, shared::planete::air::Normales) {
        let (lat, haut, mut n) = self.climat_le(p, jour_monde);
        let h = |k: u32| (shared::util::hash(p[0] >> 19, (jour_monde / 91) as i32, p[2] >> 19, self.world.seed ^ self.dim as u32 ^ k) as f64 + 0.5) / 4_294_967_296.0;
        // Un tirage de Gauss (Box et Muller), qui en donne deux.
        let (r, a) = ((-2.0 * h(0xB1E5).ln()).sqrt(), std::f64::consts::TAU * h(0x5EC5));
        let (mouille, chaud) = (r * a.cos(), r * a.sin());
        const ECART: f64 = 0.33;
        n.pluie *= (ECART * mouille - ECART * ECART / 2.0).exp() as f32;
        n.nuages = (n.nuages as f64 + 6.0 * mouille).clamp(0.0, 100.0) as _;
        n.degres += chaud as f32;
        (lat, haut, n)
    }

    /// La latitude, l'altitude et les normales du lieu : celles de la Terre, ou celles que le pays du monde donne.
    pub(crate) fn climat_le(&self, p: [i32; 3], jour_monde: u64) -> (f64, f64, shared::planete::air::Normales) {
        let jd = shared::planete::astres::instant(jour_monde, 0.5);
        let an = shared::planete::air::annee(jd);
        if shared::terre::globe(self.dim) {
            let d = shared::planete::globe::direction(p[0] as f64 + 0.5, p[2] as f64 + 0.5);
            let (lat, lon) = shared::planete::globe::latlon(d);
            let altitude = (p[1] as f64 - shared::planete::globe::RAYON).max(0.0);
            return (lat, altitude, shared::planete::air::normales(lat, lon, an));
        }
        // Les autres mondes : le lieu que leur nation declare, et l'altitude du bloc.
        let (lat, lon) = shared::vivant_jeu::lieu_du_monde(self.dim);
        (lat, (p[1] - 64).max(0) as f64, shared::planete::air::normales(lat, lon, an))
    }

    /// Le champ d'une case, cree a la premiere visite d'apres la terre du lieu.
    pub(crate) fn champ_mut(&mut self, p: [i32; 3]) -> &mut Champ {
        if !self.world.champs.contains_key(&p) {
            let (sorte, organique, ph) = self.terre_du_lieu(p);
            let mut sol = Sol::neuf(sorte, organique);
            sol.ph = ph;
            let depuis = self.horloge_jours();
            self.world.champs.insert(p, Champ { sol, plante: None, depuis });
        }
        self.world.champs.get_mut(&p).expect("le champ vient d'etre cree")
    }

    /// De quoi la terre est faite ici : sa texture, sa part de matiere organique et son pH, d'apres le bloc de terre lui-meme
    /// (sous la plante), ou, si c'est une terre labouree, d'apres ce qu'il y a dessous.
    fn terre_du_lieu(&self, p: [i32; 3]) -> (u8, f64, f64) {
        // (Une terre labouree vient toujours d'une terre : elle vaut un limon.)
        let ici = self.world.get(p).map_or(shared::blocks::STONE, |x| x.0);
        shared::vivant_jeu::terre_sous(ici, self.precip_moyenne(p))
    }

    /// Ce qu'il pleut ici dans l'annee (mm) : les terres humides sont plus acides et plus riches en humus.
    pub(crate) fn precip_moyenne(&self, p: [i32; 3]) -> f64 {
        // (`pluie` est deja la moyenne d'un jour du mois : douze mois font l'annee.)
        (0..12).map(|k| self.climat_le(p, self.day + 30 * k).2.pluie as f64).sum::<f64>() / 12.0 * 365.0
    }

    /// Rattrape le temps passe sur cette case : le sol vit, et la plante avec lui. Rend ce qui a change de stade.
    pub(crate) fn champ_rattrape(&mut self, p: [i32; 3]) {
        let maintenant = self.horloge_jours();
        let depuis = self.champ_mut(p).depuis;
        // La regle du rythme : tant de journees de plante par jour du monde, toutes sous le ciel de ce jour-la (la saison, elle,
        // ne va pas plus vite).
        let rythme = self.rythme_du_vivant();
        // (Le millionieme : un jour juste, a l'arrondi pres, est un jour.)
        let jours = (maintenant - depuis).clamp(0.0, RATTRAPE) * rythme + 1e-6;
        if jours < 1.0 {
            self.champ_mut(p).depuis = self.champ_mut(p).depuis.min(maintenant);
            return;
        }
        let arrose = self.farm_water_near(p);
        let abeilles = self.abeilles_autour(p);
        // Chaque journee a son temps : on les prend une a une, du jour laisse au jour present.
        let debut = depuis.max(maintenant - RATTRAPE);
        let temps: Vec<(Jour, f64)> = (0..jours as u32).map(|k| self.journee_le(p, (debut + k as f64 / rythme) as u64)).collect();
        // Sous un toit, la plante n'a ni le soleil ni la pluie ; sous un arbre ou pres d'un mur, une part du jour seulement.
        let (part, pluie) = self.sous_le_ciel(p);
        let c = self.world.champs.get_mut(&p).expect("le champ existe");
        for (mut j, mut et0) in temps {
            j.lumiere *= part;
            j.pluie *= pluie;
            et0 *= 0.4 + 0.6 * part;
            let au = plante::Autour { co2: plante::CO2, abeilles, et0 };
            // Un champ arrose (une riziere, un bisse, l'eau a quatre blocs) ne manque jamais d'eau.
            if arrose {
                let noyee = c.plante.as_ref().is_some_and(|q| q.culture().noyee);
                let but = 1000.0 * FOND * if noyee { c.sol.texture().pleine } else { c.sol.texture().egouttee };
                c.sol.arroser((but - c.sol.eau).max(0.0));
                // (L'eau qui vient de cote mouille aussi le dessus : la graine peut lever.)
                c.sol.sec = 0.0;
            }
            match &mut c.plante {
                Some(q) if q.morte.is_none() && !q.mure() => q.vivre(&mut c.sol, &j, &au),
                _ => {
                    let nue = 1.0 - c.plante.as_ref().map_or(0.0, |q| q.couvre());
                    c.sol.vivre(&j, et0, nue);
                }
            }
        }
        // Le reste de journee compte pour la prochaine fois.
        c.depuis = debut + jours.floor() / rythme;
    }

    /// Ce que le ciel donne a la culture posee sur cette terre : la part de sa lumiere et la part de sa pluie. A ciel
    /// ouvert, tout ; sous un feuillage, la lumiere de cote et sept gouttes sur dix ; sous un toit, pas une goutte, et la
    /// seule lumiere qui entre de cote (au plus la moitie ; toute, sous du verre). Une lanterne ne fait pas pousser le ble :
    /// ce qu'elle donne a une plante est des milliers de fois trop peu.
    fn sous_le_ciel(&self, p: [i32; 3]) -> (f64, f64) {
        // Le dessus de la plante : celui du mais est a deux blocs.
        let haute = self.world.get([p[0], p[1] + 2, p[2]]).is_some_and(|x| culture_de(x.0).is_some() && x.1 & shared::blocks::DOOR_UPPER != 0);
        let c = [p[0], p[1] + if haute { 2 } else { 1 }, p[2]];
        if !self.world.chunks.contains_key(&(p[0].div_euclid(16), p[2].div_euclid(16))) {
            return (1.0, 1.0);
        }
        let dessus = |quoi: fn(shared::blocks::B) -> bool| self.world.column_find(p[0], p[2], |b, _| quoi(b)).is_some_and(|haut| haut > c[1]);
        let pluie = if dessus(|b| b != shared::blocks::AIR && !shared::woods::is_leaves(b)) {
            0.0
        } else if dessus(shared::woods::is_leaves) {
            0.7
        } else {
            1.0
        };
        if self.sky_straight(c) == 15 {
            return (1.0, pluie);
        }
        let de_cote = self.light_levels(c, true, 0).0 as f64;
        (0.5 * ((de_cote - 8.0) / 7.0).clamp(0.0, 1.0), pluie)
    }

    /// Les abeilles dans les parages : la courge et les arbres fruitiers en ont besoin.
    fn abeilles_autour(&self, p: [i32; 3]) -> f64 {
        let r = 12;
        let ruches = self.world.hives.keys().filter(|q| (q[0] - p[0]).abs() <= r && (q[2] - p[2]).abs() <= r && (q[1] - p[1]).abs() <= r).count();
        // Sans ruche, les abeilles sauvages suffisent a moitie ; une ruche proche fait le compte.
        (0.5 + 0.5 * ruches as f64).min(1.0)
    }

    /// Le stade du bloc (0 a 7) que l'etat de la plante donne.
    pub(crate) fn stade_du_champ(&self, p: [i32; 3]) -> Option<u8> {
        let c = self.world.champs.get(&p)?;
        let q = c.plante.as_ref()?;
        Some(shared::vivant_jeu::stade(q))
    }

    /// Ce qu'une recolte rend ici (kg), et ce qu'elle laisse a la terre. `paille` : la part de paille emportee.
    pub(crate) fn recolter_champ(&mut self, p: [i32; 3], paille: f64) -> f64 {
        let Some(c) = self.world.champs.get_mut(&p) else { return 0.0 };
        let Some(q) = c.plante.take() else { return 0.0 };
        if q.morte.is_some() {
            q.enfouir(&mut c.sol);
            return 0.0;
        }
        q.couper(&mut c.sol, paille)
    }

    /// Seme cette culture sur cette case.
    pub(crate) fn semer_champ(&mut self, p: [i32; 3], culture: u8) {
        self.champ_rattrape(p);
        let depuis = self.horloge_jours();
        let c = self.champ_mut(p);
        c.plante = Some(Plante::semee(culture));
        c.depuis = depuis;
    }

    /// Ce qui freine le plus la plante d'ici, a dire au joueur.
    pub(crate) fn frein_du_champ(&self, p: [i32; 3]) -> Option<(Frein, f64)> {
        self.world.champs.get(&p)?.plante.as_ref()?.pire()
    }
}

impl Server {
    /// Le tick d'une culture qui a une vraie terre : elle vit ses journees, et son bloc suit son stade. Vrai si cette
    /// culture est suivie ici (sinon, l'ancienne regle des stades s'applique).
    pub(crate) fn tick_vivant(&mut self, p: [i32; 3], b: B, m: u8) -> bool {
        if !self.vrai_vivant() {
            return false;
        }
        // Le haut du mais suit son bas.
        if m & shared::blocks::DOOR_UPPER != 0 {
            return true;
        }
        let Some(culture) = culture_de(b) else { return false };
        let terre = [p[0], p[1] - 1, p[2]];
        let vu = shared::blocks::crop_stage(m);
        let accrochee = shared::blocks::is_stem(b) && m & shared::blocks::STEM_ATTACHED != 0;
        // Une culture que personne n'a semee ici (un champ de village, un vieux monde, une commande), ou qui n'est pas celle
        // dont la terre se souvient : on la prend ou elle en est, avec les feuilles et l'azote qu'elle doit avoir.
        let connue = self.world.champs.get(&terre).and_then(|c| c.plante.as_ref()).is_some_and(|q| q.culture == culture);
        if !connue {
            self.semer_champ(terre, culture);
            if let (Some(x), Some(c)) = (shared::vivant_jeu::stade_de_plante(b, vu), self.world.champs.get_mut(&terre)) {
                c.plante = Some(Plante::deja(culture, x));
            }
        }
        self.champ_rattrape(terre);
        let Some(q) = self.world.champs.get(&terre).and_then(|c| c.plante.as_ref()) else { return true };
        let mut stade = shared::vivant_jeu::stade_du_bloc(b, q);
        let (mure, fruit) = (q.mure(), q.fruit());
        // Accrochee a son fruit, la tige attend qu'on le cueille.
        if accrochee {
            return true;
        }
        if shared::blocks::is_stem(b) && mure && fruit >= FRUIT {
            self.nouer(p, b, terre);
            return true;
        }
        // Le mais monte quand il est assez grand ; sans place au-dessus, il reste bas.
        let double = shared::usa::cultures::double_des(b);
        let dessus = [p[0], p[1] + 1, p[2]];
        if let Some(d) = double.filter(|d| stade >= *d) {
            if self.world.get(dessus).is_some_and(|x| x.0 == shared::blocks::AIR || x.0 == b) {
                if stade != vu {
                    self.world.set(dessus, b, shared::blocks::crop_meta(stade) | shared::blocks::DOOR_UPPER);
                }
            } else {
                stade = d.saturating_sub(1);
            }
        }
        if stade != vu {
            self.world.set(p, b, shared::blocks::crop_meta(stade));
        }
        true
    }

    /// Une tige mure pose son fruit sur une case voisine, libre et sur de la terre. Elle ne vit qu'une saison : elle n'en
    /// donne qu'un, et il faut la ressemer.
    fn nouer(&mut self, p: [i32; 3], b: B, terre: [i32; 3]) {
        use shared::blocks::{self, AIR, FARMLAND};
        let depart = self.rng.range(0, 4) as usize;
        for k in 0..4 {
            let d = (depart + k) % 4;
            let v = crate::sim::DIRS4[d];
            let q = [p[0] + v[0], p[1], p[2] + v[2]];
            let libre = self.world.get(q).is_some_and(|x| x.0 == AIR);
            let sol = self.world.get([q[0], q[1] - 1, q[2]]).is_some_and(|x| blocks::is_dirt(x.0) || x.0 == FARMLAND);
            if libre && sol {
                self.world.set(q, blocks::stem_fruit(b), 0);
                self.world.set(p, b, blocks::attached_meta(d));
                if let Some(plante) = self.world.champs.get_mut(&terre).and_then(|c| c.plante.as_mut()) {
                    plante.cueillir();
                }
                return;
            }
        }
    }

    /// La plante de cette case est-elle morte ? (Le paysan l'arrache et resseme.)
    pub(crate) fn champ_mort(&self, p: [i32; 3]) -> bool {
        self.vrai_vivant() && self.world.champs.get(&[p[0], p[1] - 1, p[2]]).and_then(|c| c.plante.as_ref()).is_some_and(|q| q.morte.is_some())
    }

    /// Combien de journees une plante ou une bete vit pendant un jour du monde (la regle `rythme_du_vivant` ; 1 : la realite).
    pub(crate) fn rythme_du_vivant(&self) -> f64 {
        self.game.get(shared::gamerules::RYTHME_DU_VIVANT).max(1) as f64
    }

    /// Le vrai vivant est-il en service dans ce monde ? La regle `vrai_vivant`, et jamais dans l'Astral, qui ne change pas.
    pub(crate) fn vrai_vivant(&self) -> bool {
        self.game.on(shared::gamerules::VRAI_VIVANT) && !shared::terre::fige(self.dim)
    }
}

impl Server {
    /// Ce que vaut la recolte d'ici, au regard d'une belle annee : de 0 (rien) a 1. None s'il n'y a pas de champ suivi.
    pub(crate) fn reussite_du_champ(&self, p: [i32; 3]) -> Option<f64> {
        let q = self.world.champs.get(&p)?.plante.as_ref()?;
        if q.morte.is_some() {
            return Some(0.0);
        }
        Some(q.reussite())
    }

    /// La recolte d'une culture suivie : ce qu'elle rend, et la terre reprend le reste. `won` : ce que l'ancienne regle
    /// donnait, que l'on corrige de la reussite de la plante. Vrai si la case etait un champ suivi.
    pub(crate) fn recolte_vivante(&mut self, p: [i32; 3], b: B, m: u8, won: &mut Vec<Stack>) -> bool {
        if !self.vrai_vivant() || culture_de(b).is_none() {
            return false;
        }
        // (Casse par le haut, le mais a sa terre deux blocs plus bas.)
        let terre = [p[0], p[1] - if m & shared::blocks::DOOR_UPPER != 0 { 2 } else { 1 }, p[2]];
        let Some(part) = self.reussite_du_champ(terre) else { return false };
        // La paille reste au champ : elle rend son azote a la terre.
        self.recolter_champ(terre, 0.0);
        // Arrachee avant l'heure, elle ne rend que ce qu'on avait mis en terre.
        if shared::blocks::crop_stage(m) < shared::vivant_jeu::mur(b) {
            return true;
        }
        for st in won.iter_mut() {
            // Les graines ne dependent pas de la recolte : une plante maigre en donne autant.
            if matches!(st.id, shared::items::SEEDS | shared::items::KABOCHA_SEEDS | shared::items::KABU_SEEDS | shared::items::SUIKA_SEEDS)
                || shared::apport::objet_de(st.id).is_some_and(|n| n.mot.starts_with("graines_"))
            {
                continue;
            }
            let n = (st.n as f64 * part).round();
            // Une plante qui a fait au moins un sixieme de son potentiel rend au moins un grain.
            // (Ce qui se resseme, la carotte ou la pomme de terre, laisse toujours de quoi recommencer.)
            let semence = shared::items::place_block(st.id) == Some(b);
            st.n = if part > 1.0 / 6.0 || semence { n.max(1.0) as u8 } else { n as u8 };
        }
        won.retain(|st| st.n > 0);
        true
    }
}

impl Server {
    /// Une dose d'engrais sur la vraie terre : 12 g d'azote, 4 de phosphore et 8 de potassium par metre carre. Faux si la terre en a deja plus qu'assez.
    pub(crate) fn engrais_vivant(&mut self, terre: [i32; 3]) -> bool {
        self.champ_rattrape(terre);
        let c = self.champ_mut(terre);
        if c.sol.offre[0] > 20.0 {
            return false;
        }
        // Une vraie fumure : 120 kg d'azote, 40 de phosphore et 80 de potassium a l'hectare.
        c.sol.apporter(&sol::Apport { vite: [12.0, 4.0, 8.0], lent: [0.0, 0.0], carbone: 0.0, azote: 0.0, calcaire: 0.0 }, 1.0);
        true
    }
}

#[cfg(test)]
mod essai {
    use super::*;
    use shared::blocks::*;

    /// Au rythme de dix, cinq jours du monde font cinquante jours de ble, sous le ciel de ces cinq jours-la.
    #[test]
    fn le_rythme_du_vivant() {
        let age = |rythme: i32| {
            let (mut srv, _) = champ();
            srv.game.0[shared::gamerules::RYTHME_DU_VIVANT] = rythme;
            (srv.day, srv.time) = (75, 0.0);
            srv.semer_champ([0, 64, 0], culture_de(shared::apport::BLE).unwrap());
            for _ in 0..25 {
                srv.time += 0.2;
                (srv.day, srv.time) = (srv.day + srv.time as u64, srv.time.fract());
                srv.champ_rattrape([0, 64, 0]);
            }
            let q = srv.world.champs[&[0, 64, 0]].plante.clone().unwrap();
            println!("rythme {rythme} : {} jours, stade {:.2}, {:?}", q.age, q.stade, q.morte);
            q.age
        };
        let (un, dix) = (age(1), age(10));
        assert!((4.0..=5.0).contains(&un) && (49.0..=50.0).contains(&dix), "{un} et {dix}");
    }

    /// Toutes les cultures du jeu que la vraie terre suit.
    fn toutes() -> Vec<B> {
        (0..512u32).chain(shared::apport::BLOCS..shared::apport::BLOCS_END).filter(|b| culture_de(*b).is_some()).collect()
    }

    /// Fait passer un jour par la vraie boucle du serveur (minuit sonne dans `tick`), puis donne sa chance a la case.
    fn un_jour(srv: &mut Server, p: [i32; 3]) {
        srv.time = 0.99999;
        srv.tick();
        srv.time = 0.5;
        srv.random_tick(p);
    }

    /// Le temps des champs est celui du serveur : minuit passe dans `tick`, et la plante a un jour de plus. (`world.day`
    /// n'est recopie qu'a la sauvegarde : les champs le suivaient, et ne poussaient pas.)
    #[test]
    fn les_champs_suivent_l_horloge_du_jeu() {
        let (mut srv, p) = champ();
        srv.day = 40;
        srv.time = 0.5;
        srv.world.set(p, shared::apport::BLE, crop_meta(0));
        srv.random_tick(p);
        for _ in 0..10 {
            un_jour(&mut srv, p);
        }
        assert_eq!(srv.day, 50, "dix minuits");
        let age = srv.world.champs[&[0, 64, 0]].plante.as_ref().unwrap().age;
        assert!((9.0..=10.0).contains(&age), "dix jours de jeu font dix jours de ble : {age}");
        // Un tick toutes les 0,7 journee ne perd pas les restes : cent jours restent cent jours.
        let mut srv2 = champ().0;
        (srv2.day, srv2.time) = (40, 0.0);
        srv2.semer_champ([0, 64, 0], culture_de(shared::apport::BLE).unwrap());
        for k in 1..=100 {
            let t = 40.0 + 0.7 * k as f64;
            (srv2.day, srv2.time) = (t.floor() as u64, t.fract());
            srv2.champ_rattrape([0, 64, 0]);
        }
        let age = srv2.world.champs[&[0, 64, 0]].plante.as_ref().unwrap().age;
        assert!((69.0..=70.0).contains(&age), "soixante-dix jours : {age}");
    }

    /// Une culture que personne n'a semee (le champ d'un village, un vieux monde) continue d'ou elle en est : elle ne recule
    /// pas, ne meurt pas de n'avoir pas de feuilles, et mure, elle se moissonne.
    #[test]
    fn les_champs_deja_la_continuent() {
        let (mut srv, p) = champ();
        // Une terre neuve et nue pour chaque cas, dans le meme monde.
        let neuve = |srv: &mut Server| {
            for y in [66, 65] {
                srv.world.set([p[0], y, p[2]], AIR, 0);
            }
            srv.run_updates(2);
            srv.world.set([p[0], 64, p[2]], FARMLAND, 7);
            srv.world.champs.clear();
            srv.drops.clear();
            srv.day = 75;
        };
        for b in toutes() {
            let mur = shared::vivant_jeu::mur(b);
            for depart in 0..=mur {
                neuve(&mut srv);
                srv.world.set(p, b, crop_meta(depart));
                if shared::usa::cultures::double_des(b).is_some_and(|d| depart >= d) {
                    srv.world.set([p[0], p[1] + 1, p[2]], b, crop_meta(depart) | DOOR_UPPER);
                }
                srv.random_tick(p);
                let vu = srv.world.get(p).map(|x| (x.0, crop_stage(x.1)));
                let nom = shared::vivant_jeu::mot_de_culture(b).unwrap();
                // (Mure, la tige noue son fruit tout de suite.)
                assert_eq!(vu, Some((b, depart)), "{nom} au stade {depart} ne bouge pas au premier regard");
                let q = srv.world.champs[&[0, 64, 0]].plante.clone().unwrap();
                assert!(depart == 0 || q.masse() > 1.0, "{nom} au stade {depart} a ses feuilles : {:.1} g", q.masse());
                srv.day += 25;
                srv.random_tick(p);
                let c = &srv.world.champs[&[0, 64, 0]];
                let q = c.plante.as_ref().unwrap();
                assert!(q.morte.is_none(), "{nom} au stade {depart} vit encore apres vingt-cinq jours de juillet : {:?}", q.morte);
                assert!(crop_stage(srv.world.get(p).unwrap().1) >= depart, "{nom} ne recule pas");
            }
            // Mure, elle donne.
            neuve(&mut srv);
            srv.world.set(p, b, crop_meta(mur));
            srv.random_tick(p);
            srv.break_block(p, true);
            assert!(!srv.drops.is_empty(), "{} mure se moissonne", shared::vivant_jeu::mot_de_culture(b).unwrap());
        }
    }

    /// Mure, la tige de courge ou de pasteque donne un fruit, un seul : sa saison est finie.
    #[test]
    fn la_tige_donne_son_fruit() {
        for b in [STEM, SUIKA_STEM] {
            let (mut srv, p) = champ();
            srv.day = 75;
            srv.world.set(p, b, crop_meta(CROP_RIPE));
            srv.random_tick(p);
            let ou = |srv: &Server| (0..4).map(|d| crate::sim::DIRS4[d]).map(|v| [p[0] + v[0], p[1], p[2] + v[2]]).find(|q| srv.world.get(*q).is_some_and(|x| x.0 == stem_fruit(b)));
            let q = ou(&srv).expect("un fruit a cote de la tige");
            assert!(stem_dir(srv.world.get(p).unwrap().1).is_some(), "la tige s'y accroche");
            srv.break_block(q, true);
            srv.run_updates(4);
            for _ in 0..5 {
                un_jour(&mut srv, p);
            }
            assert!(ou(&srv).is_none(), "la tige n'en redonne pas : il faut ressemer");
        }
    }

    /// Ce que la vraie terre ne suit pas garde sa regle ; ce qu'on arrache trop tot rend sa semence ; et une plante
    /// ressemee par un autre que le joueur repart de la graine.
    #[test]
    fn semer_arracher_ressemer() {
        assert!([TEA, KOKEMOMO, SATOKIBI].iter().all(|b| culture_de(*b).is_none()), "le the, l'airelle et la canne ont leur regle");
        let (mut srv, p) = champ();
        srv.day = 75;
        srv.world.set(p, CARROT, crop_meta(0));
        srv.semer_champ([0, 64, 0], culture_de(CARROT).unwrap());
        srv.break_block(p, true);
        assert!(srv.drops.iter().any(|d| d.stack.id == shared::items::CARROT_ITEM), "la carotte mise en terre revient");
        // Le paysan moissonne et resseme : la nouvelle plante n'herite pas de l'ancienne.
        let (mut srv, p) = champ();
        srv.day = 75;
        srv.world.set(p, WHEAT, crop_meta(CROP_RIPE));
        srv.random_tick(p);
        srv.break_block(p, true);
        srv.world.set(p, WHEAT, crop_meta(0));
        srv.random_tick(p);
        assert_eq!(crop_stage(srv.world.get(p).unwrap().1), 0, "elle repart de la graine");
        // Une autre culture a la place : la terre ne se trompe pas de plante.
        srv.world.set(p, SOY, crop_meta(0));
        srv.random_tick(p);
        assert_eq!(srv.world.champs[&[0, 64, 0]].plante.as_ref().map(|q| q.culture), culture_de(SOY));
    }

    /// Le mais ne se fait pas d'ombre a lui-meme, et la pluie de l'annee se compte une fois.
    #[test]
    fn le_mais_boit_la_pluie() {
        let (mut srv, p) = champ();
        srv.world.set(p, shared::apport::MAIS, crop_meta(CROP_RIPE));
        srv.world.set([p[0], p[1] + 1, p[2]], shared::apport::MAIS, crop_meta(CROP_RIPE) | DOOR_UPPER);
        assert_eq!(srv.sous_le_ciel([0, 64, 0]), (1.0, 1.0), "tout le jour et toute la pluie");
        srv.dim = shared::terre::GLOBE;
        let mm = srv.precip_moyenne([97736822, 138, 670229]);
        println!("pluie d'une annee a Paris : {mm:.0} mm");
        assert!((500.0..900.0).contains(&mm), "Paris recoit 640 mm par an : {mm:.0}");
    }

    /// Sous un toit de pierre le ble ne fait rien : il vit de lumiere, pas de stades. Sous une serre de verre, il pousse.
    #[test]
    fn pas_de_lumiere_pas_de_grain() {
        let masse = |toit: Option<B>| {
            let (mut srv, _) = champ();
            if let Some(b) = toit {
                for dz in -12..=12 {
                    for dx in -12..=12 {
                        srv.world.set([dx, 67, dz], b, 0);
                    }
                }
            }
            srv.day = 40;
            srv.semer_champ([0, 64, 0], culture_de(shared::apport::BLE).expect("le ble est une culture"));
            srv.day = 160;
            srv.champ_rattrape([0, 64, 0]);
            srv.world.champs[&[0, 64, 0]].plante.as_ref().map_or(0.0, |q| q.masse())
        };
        let (dehors, noir, serre) = (masse(None), masse(Some(STONE)), masse(Some(GLASS)));
        let feuilles = masse(Some(shared::woods::leaves(shared::woods::HIRUGI)));
        println!("dehors {dehors:.0} g/m2, sous la pierre {noir:.0}, sous le verre {serre:.0}, sous les feuilles {feuilles:.0}");
        assert!(feuilles > 0.2 * dehors && feuilles < dehors, "un feuillage laisse passer une part de la pluie et du jour : {feuilles:.0}");
        assert!(noir < 0.2 * dehors, "dans le noir rien ne pousse : {noir:.0} contre {dehors:.0}");
        assert!(serre > 0.3 * dehors, "le verre laisse passer le jour : {serre:.0} contre {dehors:.0}");
    }

    /// Un champ de ble d'hiver sur un limon de Paris, en plein ciel.
    fn champ() -> (Server, [i32; 3]) {
        let mut srv = Server::new(11, None);
        srv.dim = shared::terre::SUISSE;
        srv.world.dim = srv.dim;
        for dz in -1..=1 {
            for dx in -1..=1 {
                srv.world.ensure((dx, dz));
            }
        }
        for dz in -3..=3 {
            for dx in -3..=3 {
                for y in 65..shared::chunk::H as i32 {
                    if srv.world.get([dx, y, dz]).is_some_and(|b| b.0 != AIR) {
                        srv.world.set([dx, y, dz], AIR, 0);
                    }
                }
                srv.world.set([dx, 64, dz], FARMLAND, 7);
            }
        }
        srv.run_updates(2);
        (srv, [0, 65, 0])
    }

    /// Un ble seme au printemps leve, grandit et murit en une saison ; il n'avance pas d'un seul tick au hasard mais vit ses
    /// journees, et son bloc suit son stade.
    #[test]
    fn le_ble_vit_sa_saison() {
        let (mut srv, p) = champ();
        srv.world.set(p, shared::apport::BLE, crop_meta(0));
        srv.day = 40;
        srv.semer_champ([0, 64, 0], culture_de(shared::apport::BLE).expect("le ble est une culture"));
        let s0 = &srv.world.champs[&[0, 64, 0]].sol;
        println!("terre : eau {:.0} mm, N {:.1} g/m2, humus {:.0} g de carbone, ph {:.1}", s0.eau, s0.offre[0], s0.humus, s0.ph);
        let mut stades = vec![];
        for mois in 0..9 {
            srv.day = 60 + mois * 20;
            srv.champ_rattrape([0, 64, 0]);
            let c = &srv.world.champs[&[0, 64, 0]];
            let q = c.plante.as_ref().expect("la plante est la");
            stades.push((srv.day, q.stade, q.masse(), srv.stade_du_champ([0, 64, 0]).unwrap_or(0)));
        }
        for (j, stade, masse, bloc) in &stades {
            println!("jour {j} : stade {stade:.2}, {:.0} g/m2, bloc {bloc}", masse);
        }
        let mur = stades.iter().find(|x| x.1 >= 2.0).expect("il murit dans l'annee");
        // Un ble de printemps seme en avril se moissonne en aout : cent a cent quarante jours.
        assert!((100..=180).contains(&(mur.0 - 40)), "le ble de printemps murit en quatre mois : {} jours", mur.0 - 40);
        assert!(mur.3 == CROP_RIPE && stades[0].3 < CROP_RIPE, "le bloc suit le stade");
        // Sans engrais, un limon ne donne que deux a trois tonnes a l'hectare ; avec, deux fois plus.
        let maigre = srv.recolter_champ([0, 64, 0], 1.0);
        let (mut srv2, _) = champ();
        srv2.day = 40;
        srv2.engrais_vivant([0, 64, 0]);
        srv2.engrais_vivant([0, 64, 0]);
        srv2.semer_champ([0, 64, 0], culture_de(shared::apport::BLE).unwrap());
        srv2.day = 40 + 200;
        srv2.champ_rattrape([0, 64, 0]);
        let gras = srv2.recolter_champ([0, 64, 0], 1.0);
        println!("ble sans engrais : {:.1} t/ha ; avec : {:.1} t/ha", 10.0 * maigre, 10.0 * gras);
        assert!((1.2..4.0).contains(&(10.0 * maigre)), "sans engrais : {:.1} t/ha", 10.0 * maigre);
        assert!(gras > 1.6 * maigre, "l'engrais double la recolte : {:.1} contre {:.1} t/ha", 10.0 * gras, 10.0 * maigre);
    }

    /// La terre s'epuise : trois bles de suite sans rien lui rendre, et le troisieme rend moins que le premier. Du fumier, et
    /// elle se refait.
    #[test]
    fn la_terre_s_epuise_et_se_refait() {
        let semer = |srv: &mut Server, debut: u64| -> f64 {
            srv.day = debut;
            srv.semer_champ([0, 64, 0], culture_de(shared::apport::BLE).unwrap());
            srv.day = debut + 200;
            srv.champ_rattrape([0, 64, 0]);
            srv.recolter_champ([0, 64, 0], 1.0)
        };
        let (mut srv, _) = champ();
        // Vingt ans de ble sur ble, tout emporte : comme a Broadbalk, la recolte tombe vers une tonne a l'hectare.
        let maigres: Vec<f64> = (0..20).map(|k| semer(&mut srv, 80 + k * 365)).collect();
        println!("ble sur ble, t/ha : {:.1?} ; azote restant {:.1} g/m2, humus {:.0} g", maigres.iter().map(|x| 10.0 * x).collect::<Vec<_>>(), srv.world.champs[&[0, 64, 0]].sol.offre[0], srv.world.champs[&[0, 64, 0]].sol.humus);
        // (Les annees ne se valent pas : on compare cinq annees a cinq annees.)
        let cinq = |l: &[f64]| l.iter().sum::<f64>() / 5.0;
        let (debut, fin) = (cinq(&maigres[..5]), cinq(&maigres[15..]));
        assert!(fin < 0.8 * debut, "la terre s'epuise : {:.1} contre {:.1} t/ha", 10.0 * fin, 10.0 * debut);
        // Dix kilos de fumier par metre carre chaque annee, et le ble retrouve ses forces.
        let mut gras = 0.0;
        for k in 20..25 {
            srv.champ_mut([0, 64, 0]).sol.apporter(&sol::FUMIER, 10.0);
            gras = semer(&mut srv, 80 + k * 365);
        }
        println!("apres cinq ans de fumier : {:.1} t/ha", 10.0 * gras);
        assert!(gras > maigres[19] * 1.5, "le fumier la refait : {:.1} contre {:.1} t/ha", 10.0 * gras, 10.0 * maigres[19]);
    }

    /// Deux terres differentes sous le meme ciel ne rendent pas la meme chose : le sable ne garde pas l'eau.
    #[test]
    fn la_terre_du_lieu_compte() {
        let (srv, _) = champ();
        let limon = srv.terre_du_lieu([0, 64, 0]);
        assert_eq!(limon.0, 0, "une terre labouree vaut un limon");
        let mut srv2 = srv;
        srv2.world.set([0, 64, 0], SAND, 0);
        let sable = srv2.terre_du_lieu([0, 64, 0]);
        assert_eq!(sable.0, 1, "le sable reste du sable");
        assert!(sable.1 < limon.1, "le sable porte moins d'humus");
        // La tourbe d'un marais est acide et bourree d'humus.
        srv2.world.set([0, 64, 0], shared::apport::TOURBE, 0);
        let tourbe = srv2.terre_du_lieu([0, 64, 0]);
        assert!(tourbe.0 == 4 && tourbe.1 > 10.0 * limon.1 && tourbe.2 < limon.2 - 1.0, "la tourbe : {tourbe:?}");
    }

    /// Les champs se gardent et se relisent : le fichier dit tout de la terre et de sa plante.
    #[test]
    fn les_champs_se_gardent() {
        let (mut srv, _) = champ();
        srv.day = 100;
        srv.semer_champ([0, 64, 0], culture_de(shared::apport::BLE).unwrap());
        srv.day = 190;
        srv.champ_rattrape([0, 64, 0]);
        let dossier = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../target/essais-champs"));
        std::fs::create_dir_all(dossier).expect("le dossier d'essai");
        ecrire(dossier, 42, &srv.world.champs);
        let relu = lire(dossier, 42);
        std::fs::remove_file(fichier(dossier, 42)).ok();
        assert_eq!(relu.len(), srv.world.champs.len());
        let (a, b) = (&relu[&[0, 64, 0]], &srv.world.champs[&[0, 64, 0]]);
        assert!((a.sol.eau - b.sol.eau).abs() < 1e-6 && (a.sol.humus - b.sol.humus).abs() < 1e-6, "le sol relu est le meme");
        let (qa, qb) = (a.plante.as_ref().unwrap(), b.plante.as_ref().unwrap());
        assert!((qa.stade - qb.stade).abs() < 1e-6 && (qa.masse() - qb.masse()).abs() < 1e-6, "la plante relue est la meme");
    }
}

impl Server {
    /// Ce que la houe dit d'une terre, une ligne par sujet : sa sorte, son eau, son azote et son pH ; le temps du jour ;
    /// sa plante et ce qui l'a le plus freinee ; l'eau voisine ou l'ombre.
    pub(crate) fn fiche_du_champ(&mut self, terre: [i32; 3]) -> Vec<String> {
        use shared::usa::dits::dit;
        self.champ_rattrape(terre);
        let (arrose, part) = (self.farm_water_near(terre), self.sous_le_ciel(terre).0);
        let (j, et0) = self.journee_de(terre);
        let frein = self.frein_du_champ(terre);
        let c = &self.world.champs[&terre];
        let s = &c.sol;
        let mut lignes = vec![
            dit(
                "Terre : {}, {} % d'eau, {} kg d'azote à l'hectare, pH {}.",
                &[s.texture().nom, &format!("{:.0}", 100.0 * s.fraiche()), &format!("{:.0}", 10.0 * s.offre[0]), &format!("{:.1}", s.ph)],
            ),
            dit("Aujourd'hui : {} degrés, l'air boit {} mm d'eau.", &[&format!("{:.0}", j.t), &format!("{et0:.1}")]),
        ];
        if let Some(q) = &c.plante {
            lignes.push(shared::vivant_jeu::fiche_de_la_plante(q));
        }
        if let Some((f, part)) = frein.filter(|x| x.1 >= 0.01) {
            lignes.push(dit("Ce qui l'a le plus freinée : {} ({} % de récolte en moins).", &[shared::vivant_jeu::dit_du_frein(f), &format!("{:.0}", 100.0 * part)]));
        }
        if arrose {
            lignes.push(dit("Une eau voisine arrose cette terre.", &[]));
        }
        if part < 1.0 {
            lignes.push(dit("À l'ombre : cette terre n'a que {} % du jour.", &[&format!("{:.0}", 100.0 * part)]));
        }
        lignes
    }
}

impl Server {
    /// La vitrine des champs (EPICUBE_VITRINE_CHAMPS=<jours>) : huit cultures semees cote a cote, dont une sans engrais, une
    /// bien nourrie, une sur du sable et une a l'ombre ; le tout avance de tant de jours, avec un panneau par bande.
    pub(crate) fn batir_vitrine_champs(&mut self, o: [i32; 3], jours: u64) {
        use shared::apport as ap;
        use shared::blocks::*;
        let cultures: [(B, &str); 8] = [
            (ap::BLE, "ble, sans rien"),
            (ap::BLE, "ble, bien nourri"),
            (ap::MAIS, "mais, bien nourri"),
            (ap::POMMES_DE_TERRE, "pommes de terre"),
            (ap::BETTERAVES, "betteraves"),
            (ap::BLE, "ble sur du sable"),
            (ap::BLE, "ble a l'ombre"),
            (WHEAT, "riz, les pieds dans l'eau"),
        ];
        // On seme au 15 avril qui vient : le climat du lieu est le vrai, une graine d'hiver ne montrerait rien.
        for _ in 0..366 {
            let an = shared::planete::air::annee(shared::planete::astres::instant(self.day, 0.5));
            if (an * 365.0 - 105.0).abs() < 1.0 {
                break;
            }
            self.day += 1;
        }
        // Un sol plat et degage, pour voir les huit bandes d'un coup.
        for dz in -10..=15 {
            for dx in -18..=17 {
                let q = [o[0] + dx, o[1], o[2] + dz];
                for dy in 0..=40 {
                    self.world.set([q[0], q[1] + dy, q[2]], AIR, 0);
                }
                self.world.set([q[0], q[1] - 1, q[2]], GRASS, 0);
                self.world.set([q[0], q[1] - 2, q[2]], DIRT, 0);
            }
        }
        let jour0 = self.day;
        for (k, (b, _)) in cultures.iter().enumerate() {
            let x = o[0] - 8 + 2 * k as i32;
            for dz in 0..5 {
                let terre = [x, o[1] - 1, o[2] + dz];
                self.world.champs.remove(&terre);
                // Du sable sous la sixieme bande, de l'eau a cote du riz, de la terre ailleurs.
                if k == 5 {
                    self.world.set([x, o[1] - 2, o[2] + dz], SAND, 0);
                    self.world.set(terre, SAND, 0);
                    self.champ_mut(terre);
                }
                self.world.set(terre, FARMLAND, if k == 7 { 7 } else { 0 });
                self.world.set([x, o[1], o[2] + dz], *b, crop_meta(0));
                // Les champs nourris recoivent deux doses.
                if matches!(k, 1 | 2 | 3 | 4) {
                    self.engrais_vivant(terre);
                    self.engrais_vivant(terre);
                }
                if k == 7 {
                    self.world.set([x + 1, o[1] - 1, o[2] + dz], WATER, 0);
                }
                // La septieme est sous un toit : elle n'a pas de lumiere.
                if k == 6 {
                    self.world.set([x, o[1] + 3, o[2] + dz], STONE, 0);
                }
                self.semer_champ(terre, culture_de(*b).unwrap_or(0));
            }
        }
        // On avance le monde des jours demandes, et chaque champ vit les siens.
        self.day = jour0 + jours;
        for (k, (b, nom)) in cultures.iter().enumerate() {
            let x = o[0] - 8 + 2 * k as i32;
            for dz in 0..5 {
                self.champ_rattrape([x, o[1] - 1, o[2] + dz]);
                if let Some(stade) = self.stade_du_champ([x, o[1] - 1, o[2] + dz]) {
                    self.world.set([x, o[1], o[2] + dz], *b, crop_meta(stade));
                }
            }
            let fiche = self.fiche_du_champ([x, o[1] - 1, o[2]]).join(" | ");
            println!("vitrine des champs | {nom} : {fiche}");
        }
    }
}
