//! La vie des betes au temps du monde : les petits qui grandissent, le repos entre deux portees, la laine qui repousse, et les
//! meres qui portent leur petit le temps qu'il faut (`shared::temps::gestation`, `enfance`).
//!
//! Chaque bete se souvient de l'age du monde ou on l'a vue pour la derniere fois : celle qu'on retrouve apres une absence a vieilli.
//! Les betes de la ferme (`etable`) ont leur propre vie, jour par jour ; les creatures des contes grandissent en un jour.
use super::*;
use crate::world::MobSave;
use shared::usa::dits::dit;
use shared::mobs as mk;
use shared::temps::{self as vrai, JOUR};

/// Le temps d'une creature.
#[derive(Default)]
pub(crate) struct Vie {
    /// L'age du monde a la derniere visite.
    pub vu: Option<f64>,
    /// Ce qu'un petit doit encore prendre d'age, a son prochain pas.
    pub du: f64,
    /// Le petit qu'elle porte, deja tout entier : l'age du monde ou il nait, et lui.
    pub portee: Option<Box<(f64, MobSave)>>,
}

impl Vie {
    /// Pour la sauvegarde : l'heure, le repos ; et le petit, en octets.
    pub(crate) fn en_nombres(&self, repos: f64) -> Vec<f64> {
        let repos = repos.max(0.0);
        match (&self.portee, self.vu) {
            (Some(p), vu) => vec![vu.unwrap_or(0.0), repos, p.0],
            (None, Some(vu)) => vec![vu, repos],
            _ => Vec::new(),
        }
    }

    pub(crate) fn petit(&self) -> Vec<u8> {
        self.portee.as_ref().and_then(|p| bincode::serialize(&p.1).ok()).unwrap_or_default()
    }

    /// (sa vie, le repos qui lui reste)
    pub(crate) fn de(n: &[f64], petit: &[u8]) -> (Vie, f64) {
        if n.iter().any(|x| !x.is_finite()) {
            return Default::default();
        }
        let portee = n.get(2).and_then(|t| Some(Box::new((*t, bincode::deserialize::<MobSave>(petit).ok()?))));
        (Vie { vu: n.first().copied(), du: 0.0, portee }, n.get(1).copied().unwrap_or(0.0))
    }
}

/// La toison d'un tanuki, qu'aucune loi du vivant ne suit : quatre mois.
const TOISON: f64 = 4.0 * vrai::MOIS;
/// Un œuf par jour ou presque.
const PONTE: f64 = 1.15 * JOUR;

impl mobs::Mob {
    /// Nourrir un petit ne le fait grandir plus vite que dans les contes.
    pub(crate) fn mange_et_grandit(&mut self) {
        if !vrai::vraie(self.espece()) {
            self.age *= 0.9;
        }
    }
}

impl Server {
    /// Une fois par seconde : chaque creature vit le temps qui a passe pour elle.
    pub(crate) fn vieillir(&mut self) {
        let age = self.temps.age;
        let mut naissances = Vec::new();
        for m in &mut self.mobs {
            let pas = age - m.vie.vu.replace(age).unwrap_or(age);
            if pas <= 0.0 || m.dead || m.hp <= 0.0 {
                continue;
            }
            m.breed_cd -= pas;
            if m.ferme.is_none() {
                if m.age < 0.0 && !m.age_lock {
                    m.vie.du += pas * mk::BABY_TIME / vrai::enfance(m.espece());
                }
                if m.kind == mk::SHEEP && m.shorn > 0.0 {
                    m.shorn = (m.shorn - pas / TOISON).max(0.0);
                }
                m.egg -= pas / PONTE;
            }
            if m.vie.portee.as_ref().is_some_and(|p| p.0 <= age) {
                naissances.extend(m.vie.portee.take().map(|p| (m.pos, m.name.is_some() || m.pet.kept, p.1)));
            }
        }
        for (pos, connue, mut petit) in naissances {
            petit.pos = pos.to_array();
            petit.age = -mk::BABY_TIME;
            self.restore_mob(petit);
            // (Il ne vient pas d'une sauvegarde : le rang des autres ne change pas.)
            self.world.restored.pop();
            if connue {
                self.dire_pres(pos, "Un petit est né.");
            }
        }
    }

    /// Pour les essais : les meres sont a terme.
    #[cfg(test)]
    pub(crate) fn mettre_bas(&mut self) {
        self.vieillir();
        for p in self.mobs.iter_mut().filter_map(|m| m.vie.portee.as_mut()) {
            p.0 = self.temps.age;
        }
        self.ecouler(1.0);
        self.vieillir();
    }

    /// Le petit `id` vient d'etre fait, avec tout ce qu'il tient de ses parents : la mere le porte jusqu'a son heure.
    pub(crate) fn porter(&mut self, mere: usize, id: u32) {
        let Some(k) = self.mobs.iter().position(|m| m.id == id) else { return };
        let espece = self.mobs[k].espece();
        let jours = vrai::gestation(espece);
        let petit = self.mob_save(&self.mobs[k], &HashMap::new());
        // Il est le dernier venu : le rang des autres ne bouge pas.
        self.mobs.remove(k);
        let terme = self.temps.age + jours;
        let Some(m) = self.mobs.get_mut(mere) else { return };
        m.vie.portee = Some(Box::new((terme, petit)));
        m.breed_cd = jours + JOUR;
        let pos = m.pos;
        self.dire_pres(pos, &dit("Un petit est en route : il naîtra dans {}.", &[&vrai::dire(jours)]));
    }
}
