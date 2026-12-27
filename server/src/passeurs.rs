//! Ceux qui demandent un service d'un pays a l'autre, et ce que font leurs quetes et celles des contes suisses
//! (lot G14 ; les gens, leurs villages et leurs quetes sont dans `shared::suisse::ouvrages::PASSEURS`) :
//! - Anneli confie un chaudron a poser dans la prairie d'Amerique, puis huit vaches a y mener ;
//! - maitre Aubin confie une montre a regler sur la cloche d'un temple du Japon ;
//! - Shin'ichi demande un refuge sur une arete ; Hanae cherche la montagne d'une histoire qu'elle a lue.
//!
//! Et les contes : la pomme, le pont d'une nuit, l'enfant a ramener a l'alpage.
use super::*;
use crate::commune::{cle, BOURG};
use crate::contes::{LONGUEUR_DU_PONT, PETITE_FILLE, POMME, PONT, PONT_D_UNE_NUIT};
use glam::DVec3 as Vec3;
use shared::apport as ap;
use shared::mobs as mk;
use shared::proto::chat::INFO;
use shared::suisse::ouvrages::{Passeur, CHAUDRON, HEURE, HUIT_VACHES, MONTAGNE, PASSEURS, REFUGE};
use shared::usa::dits::dit;

/// L'etiquette d'un passeur (son rang suit), et celle de qui marche avec un joueur (son compte suit).
const PASSEUR: &str = "passeur:";
const SUIT: &str = "suit:";
/// Quarante blocs pour la pomme.
const LOIN: f64 = 40.0;
/// Un refuge se batit a cette hauteur, ou plus haut.
const ARETE: f64 = 210.0;
/// Sur la Terre : deux mille cinq cents metres.
const ARETE_VRAIE: f64 = 2500.0;

/// Quelqu'un qui marche avec un joueur : l'enfant ou la voyageuse, et l'alpage ou l'on va.
pub(crate) struct Compagnon {
    pub mob: u32,
    pub quete: u8,
    but: Option<Vec3>,
}

/// Ce que dit un passeur : en confiant sa quete, en attendant, en remerciant.
fn mots(k: u8) -> ([&'static str; 2], &'static str, &'static str) {
    match k {
        CHAUDRON => (
            ["« Mes cousins sont partis en 1845, avec tout Glaris derrière eux. Ils ont des vaches, là-bas. Pas de chaudron. »", "« Porte-leur celui-ci. Pose-le dans l'herbe de la prairie, et reviens me dire si ça sent bon. »"],
            "« Le chaudron, la prairie, l'Amérique. Il est lourd ? C'est normal, il est à moitié plein de souvenirs. »",
            "« Ils font du fromage là-bas ? Alors ils sont encore d'ici. Merci. Tiens, j'ai cousu ça pour toi. »",
        ),
        HEURE => (
            ["« En 1864, un horloger d'ici a signé un traité avec le Japon. Il voulait vendre des montres. Là-bas, les heures n'avaient pas toutes la même longueur. »", "« Celle-ci retarde d'un pays entier. Règle-la sur la cloche d'un temple du Japon, et rapporte-la-moi. »"],
            "« Une cloche de temple, au Japon. Touche-la avec la montre. Et ne la secoue pas. »",
            "« Écoute… Elle bat comme là-bas. Garde celle-ci, elle sonne les heures dans le noir. »",
        ),
        REFUGE => (
            ["« Je suis monté là-haut par une arête que personne n'avait finie. Trois guides d'ici m'ont montré où poser les pieds. »", "« L'arête n'a pas d'abri. Bâtis-y un toit, un lit, un feu. Le suivant te remerciera sans te connaître. »"],
            "« Un toit, un lit, un feu, très haut, là où ça tombe des deux côtés. Prends la corde. »",
            "« Il tient au vent ? Alors quelqu'un, une nuit de tempête, dira ton nom. Prends mes gants, ils connaissent la corde. »",
        ),
        MONTAGNE => (
            ["« J'ai lu un livre, petite, au Japon. Une enfant, une cabane, une montagne. J'ai pris un bateau, puis un train, puis un autre train. »", "« Tu connais cette montagne ? Emmène-moi là où pousse l'edelweiss. Je marche bien. »"],
            "« Je te suis. L'edelweiss, ça pousse haut, non ? »",
            "« C'est là. C'est exactement là. Je reste un peu… Prends ma pelerine, tu redescends et moi non. »",
        ),
        _ => (
            ["« Le chaudron ne suffit pas : il faut du lait. En 1869, un taureau et sept vaches brunes ont pris le bateau. Toi, tu as un portail. »", "« Fais-en passer huit. Avec une corde, ou du grain. Ne cours pas, elles n'aiment pas ça. »"],
            "« Huit vaches brunes, dans l'herbe d'Amérique. Compte-les bien, il y en a toujours une qui s'arrête. »",
            "« Huit ? Toutes les huit ? Elles vont avoir de la place. Et nous, on aura des cousines. »",
        ),
    }
}

impl Server {
    /// Le carnet de Suisse tenu en main (G15) : il se relit partout, meme rentre au Japon.
    pub(crate) fn relire_la_suisse(&mut self, id: u32) {
        self.ouvrir_le_carnet_de(id, shared::terre::SUISSE);
    }

    pub(crate) fn tick_passeurs(&mut self) {
        if self.tick % 20 != 9 || self.commune().is_none() && self.vie.quetes.is_empty() {
            return;
        }
        self.poster_les_passeurs();
        for (id, p) in self.presents() {
            self.marcher_ensemble(id, p);
            self.regarder_le_refuge(id, p);
            self.compter_les_vaches(id, p);
            self.la_chevre_d_abord(id);
        }
        self.renvoyer_les_perdus();
    }

    /// Chacun vit dans les villages de sa sorte ; il y est des qu'un joueur s'en approche, une fois pour toutes.
    fn poster_les_passeurs(&mut self) {
        if !self.commune().is_some_and(|c| c.main_levee) {
            return;
        }
        for a in self.ambiances_ici() {
            let (x, z) = (a.place.x as i32, a.place.z as i32);
            let Some(mot) = self.villes_ici(x, z, x, z).into_iter().find(|v| cle(self.dim, v) == a.cle).map(|v| v.sorte.mot()) else { continue };
            for (k, q) in PASSEURS.iter().enumerate().filter(|(_, q)| q.sortes.contains(&mot.as_str())) {
                if self.vie.passeurs.insert(format!("{} {k}", a.cle)) {
                    let corps = if q.du_japon { mk::VILLAGER } else { self.habitant_ici() };
                    let p = self.se_tenir(a.place + Vec3::new(q.a[0] as f64, 0.0, q.a[1] as f64));
                    self.venir(corps, p, 0.0, q.nom, format!("{PASSEUR}{k}"));
                }
            }
        }
    }

    /// Fait venir quelqu'un qui a un nom et une etiquette.
    fn venir(&mut self, corps: mk::Espece, p: Vec3, age: f64, nom: &str, etiquette: String) -> u32 {
        let id = self.next_drop;
        self.spawn_mob(corps, p, age, mk::max_hp(mk::VILLAGER));
        if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
            if age >= 0.0 {
                m.folk = village::Folk::of(shared::registre::PAYS + 13, id as u64);
                m.folk.set_corps(corps);
                (m.folk.level, m.folk.xp) = (2, 10);
            }
            m.tags.push(etiquette);
            m.name = Some(nom.to_string());
        }
        id
    }

    /// Un mot a un passeur : il confie sa quete, l'attend, ou remercie. Faux : il n'a rien a demander, il commerce.
    pub(crate) fn parler_au_passeur(&mut self, id: u32, mob: u32) -> bool {
        let Some((qui, pos)) = self.mobs.iter().find(|m| m.id == mob).and_then(|m| Some((m.tags.iter().find_map(|t| t.strip_prefix(PASSEUR)?.parse::<usize>().ok())?, m.pos))) else { return false };
        let Some(q): Option<&Passeur> = PASSEURS.get(qui) else { return false };
        let Some(k) = q.quetes.iter().copied().find(|k| !self.quete_de(id, *k).is_some_and(|q| q.fini)) else { return false };
        let dis = |s: &Server, t: &str| s.tell(id, &format!("{} : {}", q.nom, dit(t, &[])), INFO);
        let (donne, attend, merci) = mots(k);
        self.sound([pos.x as i32, pos.y as i32, pos.z as i32], shared::proto::sound::FOLK, 0);
        match self.quete_de(id, k).map(|q| q.fait) {
            None => {
                donne.iter().for_each(|t| dis(self, t));
                self.commencer(id, k);
                match k {
                    CHAUDRON => self.give(id, Stack::new(ap::CHAUDRON_EMIGRANT, 1)),
                    HEURE => self.give(id, Stack::new(ap::MONTRE_TRAITE, 1)),
                    MONTAGNE => self.emmener(id, mob, k),
                    _ => {}
                }
            }
            Some(0) => {
                dis(self, attend);
                // L'objet perdu se redonne.
                let objet = match k { CHAUDRON => ap::CHAUDRON_EMIGRANT, HEURE => ap::MONTRE_TRAITE, _ => return true };
                if self.clients.get(&id).is_some_and(|c| !c.inv.iter().flatten().any(|s| s.id == objet)) {
                    self.give(id, Stack::new(objet, 1));
                }
            }
            Some(_) => {
                if k == HEURE && !self.reprendre(id, ap::MONTRE_TRAITE) {
                    dis(self, attend);
                    return true;
                }
                dis(self, merci);
                self.finir(id, k);
            }
        }
        true
    }

    /// Prend un objet dans le sac de ce joueur ; faux s'il ne l'a pas.
    fn reprendre(&mut self, id: u32, objet: items::Id) -> bool {
        let Some(c) = self.clients.get_mut(&id) else { return false };
        let Some(s) = c.inv.iter_mut().find(|s| s.is_some_and(|s| s.id == objet)) else { return false };
        *s = s.and_then(|s| (s.n > 1).then_some(Stack { n: s.n - 1, ..s }));
        c.inv_dirty = true;
        true
    }

    /// Ce que l'on devait faire la-bas est fait : reste a revenir le dire.
    fn fait_la_bas(&mut self, id: u32, k: u8, mot: &str) -> bool {
        let Some(q) = self.compte_de(id).and_then(|c| self.vie.quetes.get_mut(&c)?.get_mut(&k)).filter(|q| !q.fini && q.fait == 0) else { return false };
        q.fait = 1;
        self.tell(id, &dit(mot, &[]), INFO);
        true
    }

    // ---------------------------------------------------------------------------------- le chaudron et la montre

    /// Le chaudron de l'emigrant se pose dans l'herbe d'Amerique : il y reste, et sert.
    pub(crate) fn poser_le_chaudron(&mut self, id: u32, p: [i32; 3]) -> bool {
        let haut = [p[0], p[1] + 1, p[2]];
        let herbe = self.world.get(p).is_some_and(|b| b.0 == blocks::GRASS) && self.world.get(haut).is_some_and(|b| b.0 == AIR || items::replaceable(b.0));
        if self.pays_ici() != shared::terre::USA || !herbe || !self.quete_en_cours(id, CHAUDRON) {
            self.info(id, &dit("Il faut l'herbe de la prairie, en Amérique.", &[]));
            return true;
        }
        if !self.may_build(id, haut) || !self.reprendre(id, ap::CHAUDRON_EMIGRANT) {
            return true;
        }
        self.world.set(haut, ap::CHAUDRON_CUIVRE, 0);
        self.sound(haut, shared::proto::sound::ANVIL, 2);
        self.fait_la_bas(id, CHAUDRON, "Le chaudron est posé. Le vent de la prairie sent déjà un peu l'alpage. Retournez le dire à Anneli.");
        true
    }

    /// La montre du traite contre la cloche d'un temple du Japon : elle sonne, et l'heure passe de l'une a l'autre.
    pub(crate) fn regler_la_montre(&mut self, id: u32, p: [i32; 3]) -> bool {
        if !self.world.get(p).is_some_and(|b| shared::bonsho::est(b.0)) {
            return false;
        }
        if self.pays_ici() != shared::terre::JAPON {
            self.info(id, &dit("Il faut la cloche d'un temple du Japon.", &[]));
            return true;
        }
        self.ring_bell(p);
        self.fait_la_bas(id, HEURE, "La cloche sonne, la montre se met à son heure. Rapportez-la à maître Aubin.");
        true
    }

    // ---------------------------------------------------------------------------------------- le refuge, les vaches

    /// Un toit, un lit, un feu, sur une arete : le refuge est bati.
    fn regarder_le_refuge(&mut self, id: u32, p: Vec3) {
        // Sur la Terre, une arete a sa vraie altitude.
        let haut = if shared::terre::globe(self.dim) { ARETE_VRAIE } else { ARETE };
        if p.y < haut || !self.commune().is_some_and(|c| c.main_levee) || !self.quete_en_cours(id, REFUGE) {
            return;
        }
        let c = [p.x.floor() as i32, p.y.floor() as i32, p.z.floor() as i32];
        let toit = (2..7).any(|y| self.world.get([c[0], c[1] + y, c[2]]).is_some_and(|(b, m)| blocks::solid(b, m)));
        let (mut lit, mut feu) = (false, false);
        for y in -1..=2 {
            for z in -5..=5 {
                for x in -5..=5 {
                    let Some((b, m)) = self.world.get([c[0] + x, c[1] + y, c[2] + z]) else { continue };
                    lit |= blocks::is_bed(b);
                    feu |= b == blocks::IRORI || chauffe(b, m);
                }
            }
        }
        // Une arete tombe des deux cotes : a douze blocs, au moins six plus bas, d'est en ouest ou du nord au sud.
        let bas = |s: &Server, dx: i32, dz: i32| s.world.column_find(c[0] + dx, c[2] + dz, |b, m| blocks::solid(b, m)).is_some_and(|h| h <= c[1] - 6);
        let arete = bas(self, 12, 0) && bas(self, -12, 0) || bas(self, 0, 12) && bas(self, 0, -12);
        if toit && lit && feu && arete {
            self.fait_la_bas(id, REFUGE, "Un toit, un lit, un feu : le refuge tient. Redescendez le dire à Shin'ichi.");
        }
    }

    fn compter_les_vaches(&mut self, id: u32, p: Vec3) {
        if self.pays_ici() != shared::terre::USA || !self.quete_en_cours(id, HUIT_VACHES) {
            return;
        }
        let n = self.mobs.iter().filter(|m| m.skin == shared::suisse::betes::VACHE_BRUNE && m.hp > 0.0 && m.pos.distance(p) < 40.0).count();
        if n >= 8 {
            self.fait_la_bas(id, HUIT_VACHES, "Huit vaches brunes broutent l'Amérique. Retournez le dire à Anneli.");
        }
    }

    // ------------------------------------------------------------------------------------------ marcher ensemble

    /// Le conte de l'enfant vient d'etre accepte : elle sort de chez elle.
    pub(crate) fn quete_commencee(&mut self, id: u32, k: u8) {
        if k == PETITE_FILLE {
            self.faire_venir(id, k);
        }
    }

    /// La voyageuse quitte la place et suit le joueur.
    fn emmener(&mut self, id: u32, mob: u32, k: u8) {
        let Some(qui) = self.compte_de(id) else { return };
        if let Some(m) = self.mobs.iter_mut().find(|m| m.id == mob) {
            m.tags.push(format!("{SUIT}{k} {qui}"));
        }
        self.alpes.compagnons.insert(id, Compagnon { mob, quete: k, but: None });
    }

    fn faire_venir(&mut self, id: u32, k: u8) {
        let (Some(p), Some(qui)) = (self.clients.get(&id).map(|c| Vec3::from(c.pos)), self.compte_de(id)) else { return };
        let la = self.se_tenir(p + Vec3::new(1.5, 0.0, 1.0));
        let corps = self.habitant_ici();
        let (nom, age, corps) = if k == PETITE_FILLE { ("Lisi", -1.0e9, corps) } else { ("Hanae", 0.0, mk::VILLAGER) };
        let mob = self.venir(corps, la, age, nom, format!("{SUIT}{k} {qui}"));
        let mut but = None;
        if let Some(seed) = self.graine_du_pays().filter(|_| k == PETITE_FILLE) {
            but = self.alpage_proche(seed, p).map(|b| Vec3::new(b[0] as f64, b[1] as f64, b[2] as f64));
            if let Some(b) = but {
                let (dx, dz) = (b.x - p.x, b.z - p.z);
                let cote = if dx.abs() > dz.abs() { if dx > 0.0 { "à l'est" } else { "à l'ouest" } } else if dz > 0.0 { "au sud" } else { "au nord" };
                self.tell(id, &dit("Lisi : « L'alpage est {}, à {} blocs. Je connais le chemin. Enfin, je connais la montagne. »", &[cote, &(dx.hypot(dz) as u32).to_string()]), INFO);
            }
        }
        self.alpes.compagnons.insert(id, Compagnon { mob, quete: k, but });
    }

    /// L'alpage le plus proche de `p`, a 6 000 blocs au plus : sur la Terre, un vrai (il n'est pas encore bati, sa place suffit).
    fn alpage_proche(&self, seed: shared::gen::Seed, p: Vec3) -> Option<[i32; 3]> {
        if !shared::terre::globe(self.dim) {
            return shared::villages::chercher_sorte(seed, p.x as i32, p.z as i32, 6000, |s| s.mot() == "alpage");
        }
        use shared::planete::{globe, lieux};
        let (lat, lon) = globe::latlon_de(p.x, p.z);
        let t = lieux::table();
        let mut v = t.autour(lat, lon, 6000.0);
        v.sort_by(|a, b| a.0.total_cmp(&b.0));
        v.into_iter().map(|v| &t.lieux[v.1]).find(|l| l.genre == lieux::Genre::Alpe).map(|l| globe::colonne_de(l.lat, l.lon)).filter(|c| (c.0 - p.x).hypot(c.1 - p.z) < 6000.0).map(|c| [c.0 as i32, p.y as i32, c.1 as i32])
    }

    /// Celle qui marche avec ce joueur le suit, et reconnait l'endroit quand on y est.
    fn marcher_ensemble(&mut self, id: u32, p: Vec3) {
        let k = [PETITE_FILLE, MONTAGNE].into_iter().find(|k| self.quete_en_cours(id, *k));
        let Some(k) = k.filter(|_| self.commune().is_some_and(|c| c.main_levee)) else {
            self.alpes.compagnons.remove(&id);
            return;
        };
        if !self.alpes.compagnons.get(&id).is_some_and(|c| c.quete == k && self.mobs.iter().any(|m| m.id == c.mob && m.hp > 0.0)) {
            // Rechargee avec le monde, ou restee derriere : on la retrouve a son etiquette, sinon elle rejoint.
            let etiquette = self.compte_de(id).map(|q| format!("{SUIT}{k} {q}"));
            match self.mobs.iter().find(|m| m.hp > 0.0 && m.tags.iter().any(|t| Some(t) == etiquette.as_ref())).map(|m| m.id) {
                Some(mob) => {
                    self.alpes.compagnons.insert(id, Compagnon { mob, quete: k, but: None });
                }
                None => self.faire_venir(id, k),
            }
        }
        let Some((mob, but)) = self.alpes.compagnons.get(&id).map(|c| (c.mob, c.but)) else { return };
        // Trop loin (un train, un telesiege, une falaise) : elle a pris le suivant.
        let au_sol = self.clients.get(&id).is_some_and(|c| c.on_ground && c.riding.is_none());
        let la = self.se_tenir(p + Vec3::new(-1.2, 0.0, 0.8));
        let Some(m) = self.mobs.iter_mut().find(|m| m.id == mob) else { return };
        m.folk.asleep = false;
        if m.pos.distance(p) > 24.0 && au_sol {
            (m.pos, m.vel) = (la, Vec3::ZERO);
        }
        let ici = m.pos;
        if ici.distance(p) > 10.0 {
            return;
        }
        let arrive = if k == PETITE_FILLE {
            let alpage = |s: &Server| s.graine_du_pays().is_some_and(|_| {
                let (x, z) = (p.x as i32, p.z as i32);
                s.villes_ici(x - 24, z - 24, x + 24, z + 24).iter().any(|v| v.sorte.mot() == "alpage")
            });
            but.is_some_and(|b| (b.x - p.x).hypot(b.z - p.z) < 32.0) || alpage(self)
        } else {
            let c = [p.x.floor() as i32, p.y.floor() as i32, p.z.floor() as i32];
            (-3..=3).any(|y| (-7..=7).any(|z| (-7..=7).any(|x| self.world.get([c[0] + x, c[1] + y, c[2] + z]).is_some_and(|b| b.0 == ap::EDELWEISS))))
        };
        if !arrive {
            return;
        }
        self.tell(id, &if k == PETITE_FILLE { dit("Lisi : « C'est ici ! Ça sent la chèvre et le foin. Tu peux garder mes souliers, je n'en ai plus besoin. »", &[]) } else { format!("Hanae : {}", dit(mots(MONTAGNE).2, &[])) }, INFO);
        // Elle reste la : elle est arrivee.
        if let Some(m) = self.mobs.iter_mut().find(|m| m.id == mob) {
            m.tags.retain(|t| !t.starts_with(SUIT) && !t.starts_with(PASSEUR));
            m.tags.push("arrivee".to_string());
        }
        self.alpes.compagnons.remove(&id);
        self.finir(id, k);
    }

    /// Qui suivait un joueur dont la quete est finie, ou en a deja une autre : le double s'en va.
    fn renvoyer_les_perdus(&mut self) {
        let miens: HashSet<u32> = self.alpes.compagnons.values().map(|c| c.mob).collect();
        let comptes: HashSet<String> = self.presents().iter().filter_map(|x| self.compte_de(x.0)).collect();
        let perdus: Vec<u32> = self.mobs.iter().filter(|m| !miens.contains(&m.id) && m.tags.iter().any(|t| t.strip_prefix(SUIT).and_then(|t| t.split_once(' ')).is_some_and(|(_, q)| comptes.contains(q)))).map(|m| m.id).collect();
        for id in perdus {
            self.mobs.retain(|m| m.id != id);
            self.broadcast(ServerMsg::MobRemove { id }, None);
        }
    }

    // ------------------------------------------------------------------------------------------------- la pomme

    pub(crate) fn pomme_touchee(&mut self, id: u32, d: f64) {
        if self.quete_en_cours(id, POMME) {
            if d >= LOIN {
                self.finir(id, POMME);
            } else {
                self.info(id, &dit("Belle flèche, mais il faut quarante blocs.", &[]));
            }
        }
    }

    /// Un trait tombe pres d'un poteau, tire de loin : la quete est perdue pour aujourd'hui.
    pub(crate) fn pomme_manquee(&mut self, id: u32, de: Vec3, ou: Vec3) {
        if !self.quete_en_cours(id, POMME) || de.distance(ou) < LOIN - 14.0 {
            return;
        }
        let c = [ou.x.floor() as i32, ou.y.floor() as i32, ou.z.floor() as i32];
        let vise = (-5..=5).any(|y| (-12..=12).any(|z| (-12..=12).any(|x| self.world.get([c[0] + x, c[1] + y, c[2] + z]).is_some_and(|b| b.0 == ap::POTEAU_POMME))));
        if vise {
            if let Some(l) = self.compte_de(id).and_then(|q| self.vie.quetes.get_mut(&q)) {
                l.remove(&POMME);
            }
            self.tell(id, &dit("Manqué. Un seul trait, c'était la règle. Revenez écouter le conteur.", &[]), INFO);
        }
    }

    // ----------------------------------------------------------------------------------------- le pont d'une nuit

    /// Un bloc pose la nuit au-dessus du vide avance le pont.
    pub(crate) fn pont_avance(&mut self, id: u32, p: [i32; 3]) {
        if !self.quete_en_cours(id, PONT_D_UNE_NUIT) || self.quete_de(id, PONT_D_UNE_NUIT).is_some_and(|q| q.fait >= LONGUEUR_DU_PONT) {
            return;
        }
        let pierre = self.world.get(p).is_some_and(|(b, m)| blocks::solid(b, m) && items::best_tool(b) == Some(items::PICK));
        let vide = (1..=8).all(|d| self.world.get([p[0], p[1] - d, p[2]]).is_some_and(|b| b.0 == AIR || b.0 == blocks::WATER));
        if !pierre || !vide || !(12_000.0..24_000.0).contains(&self.heure_du_jour()) {
            return;
        }
        if let Some(qui) = self.compte_de(id) {
            self.vie.ponts.insert(qui, p);
        }
        self.compter(id, PONT, 1);
    }

    /// Le quarantieme bloc est pose avant l'aube : reste a tromper le diable.
    pub(crate) fn pont_fini(&mut self, id: u32) {
        if let Some(q) = self.compte_de(id).and_then(|c| self.vie.quetes.get_mut(&c)?.get_mut(&PONT_D_UNE_NUIT)) {
            (q.fait, q.fin) = (LONGUEUR_DU_PONT, 0);
        }
        self.tell(id, &dit("Le pont est fini avant l'aube. Quelqu'un attend de l'autre côté, et il sent le soufre. Une chèvre d'abord !", &[]), INFO);
    }

    fn la_chevre_d_abord(&mut self, id: u32) {
        if !self.quete_en_cours(id, PONT_D_UNE_NUIT) || self.quete_de(id, PONT_D_UNE_NUIT).is_some_and(|q| q.fait < LONGUEUR_DU_PONT) {
            return;
        }
        let Some(p) = self.compte_de(id).and_then(|q| self.vie.ponts.get(&q)).copied() else { return };
        let bout = Vec3::new(p[0] as f64 + 0.5, p[1] as f64 + 1.0, p[2] as f64 + 0.5);
        if self.mobs.iter().any(|m| m.kind == mk::YAGI && m.hp > 0.0 && m.pos.distance(bout) < 3.0) {
            if let Some(q) = self.compte_de(id) {
                self.vie.ponts.remove(&q);
            }
            self.broadcast(ServerMsg::Particles { kind: 1, pos: bout.to_array(), delta: [0.8, 0.8, 0.8], speed: 0.05, count: 30 }, None);
            self.sound(p, shared::proto::sound::EXPLOSION, 0);
            self.tell(id, &dit("La chèvre passe la première. Un cri, une odeur de soufre, et plus personne. Le pont est à vous.", &[]), INFO);
            self.finir(id, PONT_D_UNE_NUIT);
        }
    }

    /// Un petit est ne : celui d'un bouquetin compte pour les trois cabris.
    pub(crate) fn cabri_ne(&mut self, id: u32, e: mk::Espece) {
        if e == shared::suisse::faune::BOUQUETIN {
            self.compter(id, crate::contes::CABRI, 1);
        }
    }
}

/// Un poele ou une cheminee allumes.
pub(crate) fn chauffe(b: blocks::B, m: u8) -> bool {
    b == ap::POELE && m & shared::ro::LIT != 0 || b == ap::TABLE_CAQUELON
}

impl crate::tour::Tour<'_> {
    /// Ou va celui qui marche avec un joueur, ou qui suit un cortege (voir `fetes_alpes`) : son but, ce qu'il regarde.
    pub(crate) fn but_du_cortege(&self, m: &mobs::Mob) -> Option<(Vec3, Vec3)> {
        if let Some((id, _)) = self.srv.alpes.compagnons.iter().find(|(_, c)| c.mob == m.id) {
            let p = self.srv.clients.get(id).map(|c| Vec3::from(c.pos)).filter(|p| p.distance(m.pos) < BOURG)?;
            return Some((p, p));
        }
        self.srv.alpes.fete.buts.get(&m.id).copied()
    }
}
