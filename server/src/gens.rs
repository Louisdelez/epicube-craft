//! Les gens d'Amerique cote serveur (etape 5) : leurs meubles, leurs machines, leurs fetes, leurs jeux.
use super::*;
use shared::apport as ap;
use shared::usa::dits::dit;

/// Jusqu'ou une cabine d'ascenseur cherche la suivante.
const COURSE: i32 = 48;

impl Server {
    /// Ouvre le four ou la machine posee en `pos` (la moitie haute d'un derrick ouvre la basse).
    pub(crate) fn open_oven(&mut self, id: u32, pos: [i32; 3]) {
        let Some((b, m)) = self.world.get(pos) else { return };
        let pos = if shared::usa::meubles::haut(b, m) { [pos[0], pos[1] - 1, pos[2]] } else { pos };
        self.world.furnaces.entry(pos).or_default();
        self.ouvrir_poste(id, pos);
    }

    /// Le derrick pose en `p` a-t-il un suintement de petrole sous lui ?
    pub(crate) fn suintement_sous(&self, p: [i32; 3]) -> bool {
        (1..=shared::usa::machines::POMPE_FOND).any(|d| self.world.get([p[0], p[1] - d, p[2]]).is_some_and(|x| x.0 == ap::SUINTEMENT))
    }

    /// Un clic droit sur un meuble : s'asseoir, tirer de l'eau, jouer un air, se servir au festin.
    pub(crate) fn meuble_use(&mut self, id: u32, pos: [i32; 3], b: blocks::B) -> bool {
        match b {
            _ if shared::usa::meubles::siege(b).is_some() => self.s_asseoir(id, pos, b),
            ap::FESTIN => self.se_servir(id, pos),
            ap::BASE_BASEBALL => self.au_marbre(id, pos),
            ap::COUPE => self.concourir(id),
            ap::RAMPE_HORNUSS => self.a_la_rampe(id, pos),
            ap::TABLE_JASS => self.a_la_table_de_jass(id, pos),
            ap::CAQUELON | ap::TABLE_CAQUELON => self.tremper_son_pain(id, pos),
            ap::DEMI_MEULE => self.racler(id, pos),
            ap::POMPE => self.remplir_a_la_pompe(id, pos),
            ap::LABORATOIRE => self.au_laboratoire(id, pos),
            _ if self.frotter_au_sel(id, pos) => true,
            _ if self.lien_use(id, pos, b) => true,
            _ => self.croise_use(id, pos, b),
        }
    }

    /// La cabine d'ascenseur : un clic droit monte a la prochaine cabine de la colonne, accroupi on descend a celle
    /// d'en dessous. Il faut deux blocs libres au-dessus de la cabine d'arrivee.
    pub(crate) fn prendre_l_ascenseur(&mut self, id: u32, pos: [i32; 3]) -> bool {
        let Some(c) = self.clients.get(&id) else { return false };
        let pas = if c.sneaking { -1 } else { 1 };
        let libre = |q: [i32; 3]| self.world.get(q).is_some_and(|(b, m)| !blocks::solid(b, m));
        let arrivee = (1..=COURSE)
            .map(|k| [pos[0], pos[1] + k * pas, pos[2]])
            .find(|q| self.world.get(*q).is_some_and(|c| c.0 == ap::ASCENSEUR) && libre([q[0], q[1] + 1, q[2]]) && libre([q[0], q[1] + 2, q[2]]));
        let Some(q) = arrivee else { return false };
        let dim = self.dim;
        self.sound(pos, shared::proto::sound::BLOC, shared::proto::sound::BLOC_COMPOST_VIDE);
        self.move_ent(crate::ordres::Ent::Player(id), [q[0] as f64 + 0.5, q[1] as f64 + 1.0, q[2] as f64 + 0.5], dim, None);
        self.sound(q, shared::proto::sound::BLOC, shared::proto::sound::BLOC_COMPOST_VIDE);
        if let Some(mot) = shared::terre::nation(dim).and_then(|n| n.carnet?.ascenseur) {
            self.decouvrir_mot(id, mot);
        }
        true
    }

    /// Un seau vide sous la pompe se remplit.
    fn remplir_a_la_pompe(&mut self, id: u32, pos: [i32; 3]) -> bool {
        if !self.clients.get(&id).is_some_and(|c| c.inv[c.sel].is_some_and(|s| s.id == items::BUCKET)) {
            return false;
        }
        // Le cylindre descend au plus a quarante-cinq metres : sous un desert, l'eau est plus bas.
        let bas = self.nappe_sous(pos);
        if bas > 45.0 {
            self.info(id, &dit("La pompe grince à vide : l'eau est à {} m sous terre, son tube n'en descend que 45.", &[&format!("{bas:.0}")]));
            return true;
        }
        // Un coup de bras monte deux litres, un peu moins quand l'eau est profonde.
        let plein = self.pompes.entry(pos).or_insert(0.0);
        *plein += 2.0 * (1.0 - bas / 90.0);
        self.puffs("eau_qui_tombe", [pos[0] as f64 + 0.5, pos[1] as f64 + 0.7, pos[2] as f64 + 0.5], [0.1, 0.05, 0.1], 0.0, 6);
        if self.pompes[&pos] < 10.0 {
            self.sound(pos, shared::proto::sound::SPLASH, 0);
            return true;
        }
        self.pompes.remove(&pos);
        let Some(c) = self.clients.get_mut(&id) else { return false };
        let Some(st) = c.inv[c.sel].filter(|s| s.id == items::BUCKET) else { return false };
        c.inv[c.sel] = (st.n > 1).then_some(Stack { n: st.n - 1, ..st });
        c.inv_dirty = true;
        self.give(id, Stack::new(items::WATER_BUCKET, 1));
        self.sound(pos, shared::proto::sound::BLOC, shared::proto::sound::BLOC_COMPOST_VIDE);
        true
    }

    /// A quelle profondeur l'eau dort sous terre (m) : ce que la pluie de l'annee y fait descendre la tient plus ou moins haut. Un metre
    /// de pluie, quatre metres ; un desert, quatre-vingts.
    pub(crate) fn nappe_sous(&self, pos: [i32; 3]) -> f64 {
        (4000.0 / self.precip_moyenne(pos).max(10.0)).clamp(1.5, 400.0)
    }

    /// Le sable mouille au bord de la mer cache ce que dit le pays (des palourdes en Amerique) : une fois sur quatre a la pelle, une sur douze sans.
    pub(crate) fn creuser_le_rivage(&mut self, id: u32, p: [i32; 3], b: blocks::B) {
        let Some(cache) = self.nation_ici().and_then(|n| n.nature.rivage) else { return };
        if b != blocks::SAND || (p[1] - self.world.graine().sea()).abs() > 2 {
            return;
        }
        let mer = (-3..=3).any(|x| (-3..=3).any(|z| shared::gen::pays_at(self.world.graine(), p[0] + x * 8, p[2] + z * 8).is_ocean()));
        let eau = (-3..=3).any(|x| (-2..=1).any(|y| (-3..=3).any(|z| self.world.water([p[0] + x, p[1] + y, p[2] + z]))));
        let pelle = self.clients.get(&id).and_then(|c| c.held()).is_some_and(|h| items::tool(h).is_some_and(|t| t.0 == items::SHOVEL));
        if mer && eau && self.rng.range(0, if pelle { 4 } else { 12 }) == 0 {
            self.drop_at_block(p, Stack::new(cache, 1));
        }
    }

    /// Le festin : huit parts, comme un gateau ; chacun en prend une quand il a faim.
    fn se_servir(&mut self, id: u32, pos: [i32; 3]) -> bool {
        let Some((b, m)) = self.world.get(pos) else { return false };
        let Some(c) = self.clients.get_mut(&id) else { return false };
        if c.hunger >= 20.0 && c.mode != shared::rules::CREATIVE {
            return false;
        }
        c.hunger = (c.hunger + PART.0).min(20.0);
        c.saturation = (c.saturation + PART.1).min(c.hunger);
        let pris = m >> 2 & 7;
        if pris >= 7 {
            self.world.set(pos, AIR, 0);
        } else {
            self.world.set(pos, b, m & 3 | (pris + 1) << 2);
        }
        true
    }
}

/// Ce que donne une part de festin : la faim, et de quoi tenir.
const PART: (f64, f64) = (4.0, 4.0);
