//! Les fetes d'un pays (lot H14 ; leur liste est dans `shared::fetes::Commune`) : a chaque pleine lune, les villes s'habillent, les habitants se retrouvent sur la
//! place, et chaque joueur y trouve quelque chose a faire, a manger ou a gagner. Le lendemain, la place est rendue.
use super::*;
use crate::commune::{cle, BOURG};
use crate::vie::Pose;
use shared::apport as ap;
use shared::fetes::{Air, Fete, Jeu, BANJO_VOIX, TU};
use shared::usa::airs::AIRS;
use shared::usa::dits::dit;
use shared::villages::Village;

/// Un air qui se joue : ou, sa note en cours, quand elle sonne.
pub(crate) struct EnCours {
    pub air: &'static Air,
    pub a: Vec3,
    pub voix: u8,
    pub note: usize,
    pub quand: u64,
}

/// Ou chercher une case libre autour de celle qu'on voulait, de la plus proche a la plus lointaine.
const AUTOUR: [(i32, i32); 17] = [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (-1, -1), (1, -1), (-1, 1), (2, 0), (-2, 0), (0, 2), (0, -2), (3, 0), (-3, 0), (0, 3), (0, -3)];

impl Server {
    pub(crate) fn jouer_l_air(&mut self, air: &'static Air, a: Vec3, voix: u8) {
        self.airs.retain(|x| x.a.distance(a) > 24.0);
        self.airs.push(EnCours { air, a, voix, note: 0, quand: self.tick });
    }

    /// La note suivante de chaque air.
    pub(crate) fn jouer_les_airs(&mut self) {
        let tick = self.tick;
        let mut sons = Vec::new();
        for e in self.airs.iter_mut() {
            while let Some(n) = e.air.notes.get(e.note).filter(|_| e.quand <= tick) {
                if n.0 != TU {
                    sons.push((e.a, e.voix, n.0));
                }
                e.quand += n.1 as u64 * e.air.pas;
                e.note += 1;
            }
        }
        self.airs.retain(|e| e.note < e.air.notes.len() || e.quand > tick);
        for (a, voix, n) in sons {
            self.sound([a.x.floor() as i32, a.y.floor() as i32, a.z.floor() as i32], shared::proto::sound::NOTE + voix, n);
        }
    }

    /// Le banjo en main : un air, le suivant a chaque fois.
    pub(crate) fn banjo(&mut self, id: u32) {
        let Some(p) = self.clients.get(&id).map(|c| Vec3::from(c.pos)) else { return };
        let k = (self.tick / 20) as usize % AIRS.len();
        self.jouer_l_air(&AIRS[k], p + Vec3::Y, BANJO_VOIX);
        self.info(id, AIRS[k].nom);
    }

    // ------------------------------------------------------------------------------------------- le jour de fete

    pub(crate) fn fete_du_bourg(&mut self, v: &Village) {
        let (cle, jour, voulue) = (cle(self.dim, v), self.jour_ici(), self.fete(self.jour_ici()));
        let place = Vec3::new(v.site[0] as f64 + 0.5, v.site[1] as f64 + 1.0, v.site[2] as f64 + 0.5);
        if let Some(p) = self.vie.fetes.get(&cle).filter(|p| voulue.is_none() || p.jour != jour).cloned() {
            self.vie.fetes.remove(&cle);
            self.defaire(&p);
            if self.fete(p.jour).is_some_and(|f| f.jeu == Jeu::Foire) {
                self.palmares(&cle, place);
            }
        }
        let Some(f) = voulue else { return };
        if !self.vie.fetes.contains_key(&cle) {
            let blocs = self.habiller(v, f);
            self.vie.fetes.insert(cle.clone(), Pose { jour, rect: [v.site[0] - 12, v.site[2] - 12, v.site[0] + 12, v.site[2] + 12], y: v.site[1], blocs });
            self.dire_au_bourg(place, &dit("C'est jour de fête : {} ! Tout le monde se retrouve sur la place dès l'après-midi.", &[f.nom]));
        }
        let t = self.heure_du_jour();
        if !(9000.0..16000.0).contains(&t) {
            return;
        }
        self.musique(f, place);
        self.accueillir(f, place);
        self.animer(f, v, place, t);
    }

    /// Pose le decor autour de la place ; ce qui ne tient pas reste dans la malle.
    fn habiller(&mut self, v: &Village, f: &Fete) -> Vec<shared::villages::Bloc> {
        let mut poses = Vec::new();
        for m in (f.decor)(v.site[0] as u32 ^ v.site[2] as u32) {
            // Sa place, ou la plus proche qui soit libre.
            let mut la = None;
            for (dx, dz) in AUTOUR {
                let (x, z) = (v.site[0] + m.a[0] + dx, v.site[2] + m.a[1] + dz);
                self.ouvrir_autour([x, v.site[1], z]);
                let vide = |y: i32| self.world.get([x, y, z]).is_some_and(|(b, _)| b == AIR || items::replaceable(b) && b != blocks::WATER);
                la = (-3..=4).map(|d| v.site[1] + d).find(|y| self.porte([x, *y, z]) && vide(*y + 1) && vide(*y + 2)).map(|y| (x, y, z));
                if la.is_some() {
                    break;
                }
            }
            let Some((x, y, z)) = la else { continue };
            for (p, b, d) in m.blocs {
                let q = ([x + p[0], y + 1 + p[1], z + p[2]], b, d);
                if self.poser_libre(q) {
                    poses.push(q);
                } else if p == [0, 0, 0] {
                    break;
                }
            }
        }
        poses
    }

    /// Un sol sur lequel on pose quelque chose : un bloc plein, ou la terre battue d'une rue.
    pub(crate) fn porte(&self, p: [i32; 3]) -> bool {
        self.world.get(p).is_some_and(|(b, d)| b == shared::tsuika::MICHI || blocks::solid(b, d) && blocks::shape(b) == blocks::Shape::Cube)
    }

    fn musique(&mut self, f: &Fete, place: Vec3) {
        let Some((air, voix)) = f.air else { return };
        if self.tick % 1200 < 10 && !self.airs.iter().any(|a| a.a.distance(place) < 24.0) {
            self.jouer_l_air(air, place + Vec3::Y, voix);
        }
    }

    /// Le mot d'accueil et le cadeau du jour, une fois par joueur et par fete.
    fn accueillir(&mut self, f: &Fete, place: Vec3) {
        let jour = self.jour_ici();
        for (id, p) in self.presents() {
            if p.distance(place) > 24.0 {
                continue;
            }
            let Some(qui) = self.compte_de(id) else { continue };
            if self.vie.cadeaux.get(&qui) == Some(&jour) {
                continue;
            }
            self.vie.cadeaux.insert(qui, jour);
            self.tell(id, &dit(f.mot, &[]), shared::proto::chat::INFO);
            for (o, n) in f.dons {
                self.give(id, Stack::new(*o, *n));
            }
            if let Some((_, mot)) = f.memoire.filter(|m| (m.0)()) {
                self.tell(id, &dit(mot, &[]), shared::proto::chat::INFO);
            }
        }
    }

    fn animer(&mut self, f: &Fete, v: &Village, place: Vec3, t: f64) {
        match f.jeu {
            // Un collier tombe pres de quelqu'un, de temps en temps.
            Jeu::Defile(pluie) if self.tick % 300 < 10 => {
                let la: Vec<Vec3> = self.presents().into_iter().map(|x| x.1).filter(|p| p.distance(place) < 24.0).collect();
                if let Some(p) = la.get(self.rng.range(0, la.len().max(1) as i32) as usize) {
                    let vel = Vec3::new(self.rng.d() - 0.5, 0.0, self.rng.d() - 0.5) * 3.0;
                    self.spawn_drop(*p + Vec3::Y * 5.0, vel, Stack::new(pluie, 1), 0.5);
                }
            }
            Jeu::Artifice(couleurs) if (12000.0..16000.0).contains(&t) && self.tick % 30 < 10 => {
                let (dx, dz) = (self.rng.range(-14, 15), self.rng.range(-14, 15));
                let haut = self.world.column_find(v.site[0] + dx, v.site[2] + dz, |b, _| b != AIR).unwrap_or(v.site[1]);
                self.fusee(Vec3::new(v.site[0] as f64 + dx as f64, haut as f64 + 1.2, v.site[2] as f64 + dz as f64), couleurs);
            }
            _ => {}
        }
    }

    // ------------------------------------------------------------------------------------------------ Halloween

    /// La fete de ce jour-la dans ce pays.
    pub(crate) fn fete(&self, jour: u64) -> Option<&'static Fete> {
        shared::fetes::fete(self.pays_ici(), jour)
    }

    /// Est-ce la nuit d'Halloween, ici ?
    pub(crate) fn halloween(&self) -> bool {
        self.fete(self.jour_ici()).is_some_and(|f| f.jeu == Jeu::Masques) && (0.5..0.97).contains(&self.heure_ici())
    }

    /// Cette nuit-la, les monstres se coiffent d'une courge.
    pub(crate) fn deguiser(&mut self) {
        if self.tick % 20 != 11 || !self.halloween() {
            return;
        }
        for m in self.mobs.iter_mut().filter(|m| m.head.is_none() && matches!(m.kind, shared::mobs::ZOMBIE | shared::mobs::SKELETON | shared::mobs::NOBUSHI)) {
            m.head = Some(Stack::new(blocks::KABOCHA_LANTERN as shared::items::Id, 1));
        }
    }

    /// « Des bonbons ou un sort ! » : un habitant, une fois par fete, en donne a chaque joueur qui vient le voir.
    pub(crate) fn quemander(&mut self, id: u32, mob: u32) -> bool {
        if !self.halloween() || !self.ambiances.iter().any(|a| a.dim == self.dim && self.mobs.iter().any(|m| m.id == mob && m.pos.distance(a.place) <= BOURG)) {
            return false;
        }
        let Some(qui) = self.compte_de(id) else { return false };
        let jour = self.jour_ici();
        self.portes.retain(|p| p.2 == jour);
        if self.portes.iter().any(|p| p.0 == qui && p.1 == mob) {
            return false;
        }
        self.portes.push((qui, mob, jour));
        let n = self.rng.range(1, 4) as u8;
        self.give(id, Stack::new(ap::BONBONS, n));
        self.info(id, &dit("« Des bonbons ou un sort ! »", &[]));
        true
    }

    // ------------------------------------------------------------------------------------------ la foire du comte

    /// La coupe : on y presente une courge, une tarte, ou la vache que l'on tient en longe. Un essai par concours.
    pub(crate) fn concourir(&mut self, id: u32) -> bool {
        let Some(c) = self.clients.get(&id) else { return false };
        let (p, tenu) = (Vec3::from(c.pos), c.held());
        if self.fete(self.jour_ici()).is_none_or(|f| f.jeu != Jeu::Foire) {
            self.info(id, &dit("La coupe attend la prochaine foire du comté.", &[]));
            return true;
        }
        let Some((cle, place)) = self.ambiances.iter().find(|a| a.dim == self.dim && a.place.distance(p) <= BOURG).map(|a| (a.cle.clone(), a.place)) else { return false };
        let vache = self.mobs.iter().find(|m| m.leash.to == Some(shared::proto::Tether::Player(id)) && bovin(m.skin) && m.age >= 0.0).map(|m| m.hp / m.max_hp());
        let hasard = self.rng.d();
        // Son rang : de 0 a 100. Une belle bete en pleine sante, une tarte sortie du four valent mieux.
        let (genre, quoi, note) = match tenu {
            Some(ap::COURGE_FRUIT) => (0, "la plus grosse courge", 30.0 + hasard * 55.0),
            Some(x) if x == blocks::KABOCHA as shared::items::Id => (0, "la plus grosse courge", 45.0 + hasard * 55.0),
            Some(ap::TARTE_POMMES | ap::TARTE_COURGE | ap::TARTE_PECANS | ap::TARTE_MYRTILLES) => (1, "la meilleure tarte", 40.0 + hasard * 60.0),
            _ if vache.is_some() => (2, "la plus belle vache", 35.0 * vache.unwrap_or(0.0) + 10.0 + hasard * 55.0),
            _ => {
                self.info(id, &dit("Présentez une courge, une tarte, ou une vache en longe.", &[]));
                return true;
            }
        };
        let Some(qui) = self.compte_de(id) else { return true };
        let ticket = format!("{qui} foire {genre}");
        if self.vie.cadeaux.get(&ticket) == Some(&self.jour_ici()) {
            self.info(id, &dit("Vous avez déjà concouru : un essai par foire.", &[]));
            return true;
        }
        self.vie.cadeaux.insert(ticket, self.jour_ici());
        // Trois voisins concourent aussi ; ce sont toujours les memes ce jour-la.
        let rival = (0..3).map(|k| shared::util::hash(k, genre, self.jour_ici() as i32, place.x as i32 as u32) % 80).max().unwrap_or(0) as f64;
        let nom = self.clients.get(&id).map(|c| c.name.clone()).unwrap_or_default();
        let _ = cle;
        if note > rival {
            self.give(id, Stack::new(ap::COUPE as shared::items::Id, 1));
            self.give(id, Stack::new(ap::DOLLAR, 5));
            self.dire_au_bourg(place, &dit("{} gagne le concours : {} !", &[&nom, quoi]));
        } else {
            self.give(id, Stack::new(ap::DOLLAR, 1));
            self.dire_au_bourg(place, &dit("{} obtient une belle deuxième place : {}.", &[&nom, quoi]));
        }
        true
    }

    /// Le concours de peche de la foire : chaque prise se pese.
    pub(crate) fn peser_la_prise(&mut self, id: u32, prise: &Stack) {
        if self.fete(self.jour_ici()).is_none_or(|f| f.jeu != Jeu::Foire) || !matches!(prise.id, ap::POISSON_CHAT | ap::ACHIGAN | items::RAW_FISH | items::RAW_SAKE) {
            return;
        }
        let (Some(c), Some(qui)) = (self.clients.get(&id), self.compte_de(id)) else { return };
        let p = Vec3::from(c.pos);
        let nom = c.name.clone();
        let Some(cle) = self.ambiances.iter().find(|a| a.dim == self.dim && a.place.distance(p) <= BOURG).map(|a| a.cle.clone()) else { return };
        let grammes = 300 + (self.rng.d().powi(2) * 11_000.0) as u32;
        let kilos = format!("{},{}", grammes / 1000, grammes % 1000 / 100);
        let mieux = self.vie.peches.get(&cle).is_none_or(|m| m.2 < grammes);
        self.info(id, &if mieux { dit("{} kg : la plus belle prise de la foire !", &[&kilos]) } else { dit("{} kg", &[&kilos]) });
        if mieux {
            self.vie.peches.insert(cle, (qui, nom, grammes));
        }
    }

    /// La foire ferme : la plus belle prise est recompensee.
    fn palmares(&mut self, cle: &str, place: Vec3) {
        let Some((qui, nom, _)) = self.vie.peches.remove(cle) else { return };
        self.dire_au_bourg(place, &dit("{} gagne le concours de pêche de la foire !", &[&nom]));
        let la = self.clients.keys().copied().find(|id| self.compte_de(*id).as_deref() == Some(&qui));
        if let Some(id) = la {
            self.give(id, Stack::new(ap::COUPE as shared::items::Id, 1));
            self.give(id, Stack::new(ap::DOLLAR, 5));
        }
    }
}

fn bovin(k: shared::mobs::Espece) -> bool {
    k == shared::usa::betes::VACHE
}
