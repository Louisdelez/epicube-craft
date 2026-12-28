//! Les mineraux de la vraie Terre dans la partie (docs/plan-terre/11-tout-sur-terre.md) : ce que rendent les roches a
//! cristaux, les trouvailles dans la roche et les minerais, et le laboratoire, qui tire d'une chose ses elements.
use super::*;
use shared::items::{self, Id};
use shared::planete::{elements, globe, mineraux};
use shared::usa::dits::dit;

/// La chance d'un mineral dans un bloc de roche, et avec un minerai.
const DANS_LA_ROCHE: f64 = 0.025;
const AVEC_LE_MINERAI: f64 = 0.2;

impl Server {
    /// Sur la Terre, ce que rend un bloc de roche ou de minerai peut porter un mineral d'ici.
    pub(crate) fn mineraux_de(&mut self, pos: [i32; 3], b: blocks::B, m: u8, rend: &mut Vec<Stack>) {
        if !shared::terre::globe(self.dim) || globe::au_coeur(pos[2] as f64) || rend.is_empty() {
            return;
        }
        let (x, z) = (pos[0] as f64 + 0.5, pos[2] as f64 + 0.5);
        if mineraux::CRISTAUX.iter().any(|c| c.0 == b) {
            // Au Toucher de soie, la roche vient entiere.
            if self.dig_ench.level(shared::ench::SILK_TOUCH) == 0 {
                let r = mineraux::ROCHES[(m as usize).min(mineraux::ROCHES.len() - 1)].0;
                let n = 1 + self.rng.range(0, 2 + self.dig_ench.level(shared::ench::FORTUNE) as i32);
                *rend = vec![Stack::new(mineraux::objet(mineraux::poche(pos, r) as usize), n as u8)];
            }
            return;
        }
        let (roche, minerai) = (mineraux::du_bloc(b), mineraux::minerai(b));
        let chance = if minerai.is_some() { AVEC_LE_MINERAI } else if roche.is_some() { DANS_LA_ROCHE } else { return };
        if self.rng.chance(chance) {
            let (lat, lon) = globe::latlon_de(x, z);
            let k = mineraux::ici(lat, lon, roche.unwrap_or(mineraux::Roche::Granite), minerai, false, self.rng.next());
            rend.push(Stack::new(mineraux::objet(k as usize), 1));
        }
    }

    /// Un clic droit sur le laboratoire : la chose en main y passe, ses elements en sortent, un de chaque.
    pub(crate) fn au_laboratoire(&mut self, id: u32, pos: [i32; 3]) -> bool {
        let Some(c) = self.clients.get_mut(&id) else { return false };
        let Some(st) = c.inv[c.sel] else {
            self.info(id, &dit("Le laboratoire attend une chose à analyser : un minéral, un minerai, un lingot, un seau d'eau, ou un bol vide pour l'air.", &[]));
            return true;
        };
        let sortent = elements::extraire(st.id);
        if sortent.is_empty() {
            self.info(id, &dit("Le laboratoire ne tire rien de cela.", &[]));
            return true;
        }
        if c.mode != shared::rules::CREATIVE {
            let s = c.sel;
            c.inv[s] = (st.n > 1).then(|| Stack { n: st.n - 1, ..st });
        }
        c.inv_dirty = true;
        // Le seau et le bol se rendent.
        let rendu: Option<Id> = match st.id {
            items::WATER_BUCKET => Some(items::BUCKET),
            items::BOWL => Some(items::BOWL),
            _ => None,
        };
        for o in sortent.iter().map(|z| elements::objet(*z)).chain(rendu) {
            self.give(id, Stack::new(o, 1));
        }
        let noms: Vec<&str> = sortent.iter().filter_map(|z| elements::element(*z)).map(|e| e.symbole).collect();
        self.sound(pos, shared::proto::sound::BLOC, shared::proto::sound::BLOC_COMPOST_VIDE);
        self.info(id, &dit("{} contient : {}", &[&items::name(st.id), &noms.join(", ")]));
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::apport as ap;

    /// La poche dit son mineral quand on la casse : celui que sa couleur annonce.
    #[test]
    fn une_poche_rend_son_mineral() {
        let mut srv = Server::new(7, None);
        srv.dim = shared::terre::GLOBE;
        let f = &mineraux::tous()[mineraux::rang("franklinite").unwrap()];
        let l = &mineraux::lieux()[f.lieux[0] as usize];
        let (x, z) = globe::colonne_de(l.lat, l.lon);
        let mut vus = std::collections::HashSet::new();
        for k in 0..400 {
            let p = [x as i32 + k % 20 * 16, 100 - k / 20 * 16, z as i32];
            let mut rend = vec![Stack::new(ap::CRISTAUX_BLANCS, 1)];
            srv.mineraux_de(p, ap::CRISTAUX_BLANCS, mineraux::Roche::Calcaire as u8, &mut rend);
            assert_eq!(rend[0].id, mineraux::objet(mineraux::poche(p, mineraux::Roche::Calcaire) as usize));
            vus.insert(rend[0].id);
        }
        assert!(vus.contains(&mineraux::objet(mineraux::rang("franklinite").unwrap())), "Franklin donne la franklinite");
        assert!(vus.len() > 40, "{}", vus.len());
        // Ailleurs que sur la Terre, rien ne change.
        srv.dim = shared::terre::JAPON;
        let mut rend = vec![Stack::new(ap::CRISTAUX_BLANCS, 1)];
        srv.mineraux_de([0, 60, 0], ap::CRISTAUX_BLANCS, 0, &mut rend);
        assert_eq!(rend, [Stack::new(ap::CRISTAUX_BLANCS, 1)]);
    }

    /// La malachite entre, le cuivre, le carbone, l'oxygene et l'hydrogene sortent.
    #[test]
    fn le_laboratoire_tire_les_elements() {
        let mut srv = Server::new(7, None);
        let (tx, _rx) = std::sync::mpsc::channel();
        let id = 1;
        srv.clients.insert(id, Client::new(tx, [0.5, 60.0, 0.5]));
        let mal = mineraux::objet(mineraux::rang("malachite").unwrap());
        let c = srv.clients.get_mut(&id).unwrap();
        c.inv = [None; 36];
        c.sel = 0;
        c.inv[0] = Some(Stack::new(mal, 2));
        assert!(srv.au_laboratoire(id, [0, 60, 0]));
        let c = &srv.clients[&id];
        assert_eq!(c.inv[0], Some(Stack::new(mal, 1)));
        for s in ["Cu", "C", "O", "H"] {
            let o = elements::objet(elements::du_symbole(s).unwrap());
            assert!(c.inv.iter().flatten().any(|x| x.id == o), "{s}");
        }
    }
}
