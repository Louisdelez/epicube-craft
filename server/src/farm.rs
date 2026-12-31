//! Ferme et cuisine : engrais, compost, cueillette du the, peche, oeufs, foyer irori et repas.
use super::*;
use shared::blocks::*;
use shared::signal::add;

/// Secondes pour cuire un aliment sur le foyer irori.

/// Ce qu'on remonte au bout de la ligne : surtout du poisson, parfois un rebut, rarement un tresor.
/// Un tirage de 0 a 1 tire d'une graine (l'usure des tresors peches).
fn rng_dur(seed: u64) -> f64 {
    (seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 11) as f64 / (1u64 << 53) as f64
}

/// Ce que remonte la ligne, comme la table de peche de Minecraft : poissons (85), objets perdus (10),
/// tresors (5) ; chaque niveau de Chance de la mer (`luck`) retire 1 aux poissons et 2 aux objets perdus, et
/// ajoute 2 aux tresors.
/// `luck` : Chance de la mer, plus la Chance, moins la Malchance (les poids des tables de Minecraft : poisson 85 − l,
/// rebut 10 − 2l, tresor 5 + 2l, jamais sous zero).
pub(crate) fn fishing_loot(rng: &mut Rng, luck: i32) -> Stack {
    let l = luck as f64;
    let (fish, junk, treasure) = ((85.0 - l).max(0.0), (10.0 - 2.0 * l).max(0.0), (5.0 + 2.0 * l).max(0.0));
    let (k, r) = (rng.d() * (fish + junk + treasure), rng.d());
    let kind = if k < fish { 0.0 } else if k < fish + junk { 0.9 } else { 1.0 };
    let id = if kind < 0.85 {
        // Les poissons : saba 60, sake 25, nettaigyo 2, fugu 13.
        if r < 0.60 {
            items::RAW_FISH
        } else if r < 0.62 {
            items::NETTAIGYO
        } else if r < 0.87 {
            items::RAW_SAKE
        } else {
            items::FUGU
        }
    } else if kind < 0.95 {
        match (r * 6.0) as u32 {
            0 | 1 => items::NORI,
            2 => items::BONE,
            3 => items::BOWL,
            4 => items::STRING,
            _ => items::STICK,
        }
    } else {
        // Un tresor (5 %), comme Minecraft : un arc ou une canne enchantes (niveau 30, tresors compris), un
        // makimono, une selle, une nafuda, ou de l'or, une perle, un diamant.
        let seed = (rng.d() * 9.0e18) as u64;
        // Comme Minecraft, l'arc et la canne peches sont tres uses : 0 a 25 % de leur solidite.
        let enchanted = |id: items::Id| Stack { ench: shared::ench::with_levels(id, 30, seed), dur: ((rng_dur(seed) * 0.25 * items::max_dur(id) as f64) as u16).max(1), ..Stack::new(id, 1) };
        return match (r * 8.0) as u32 {
            0 => enchanted(items::YUMI),
            1 => enchanted(items::FISHING_ROD),
            2 => Stack { ench: shared::ench::random_any(seed), ..Stack::new(items::MAKIMONO, 1) },
            3 => Stack::new(items::GOLD_INGOT, 1),
            4 => Stack::new(items::PEARL, 1),
            5 => Stack::new(items::SADDLE, 1),
            // G7 : la nafuda, comme dans le tresor de peche.
            6 => Stack::new(items::NAFUDA, 1),
            _ => Stack::new(items::DIAMOND, 1),
        };
    };
    Stack::new(id, 1)
}

impl Server {
    /// Le composteur en `pos` passe au cran `level` ; au septieme, il murit en vingt ticks (ComposterBlock.addItem,
    /// puis son tick planifie).
    pub(crate) fn compost_to(&mut self, pos: [i32; 3], level: u8) {
        self.world.set(pos, COMPOSTER, level.min(7));
        self.sound(pos, shared::proto::sound::BLOC, shared::proto::sound::BLOC_COMPOST_COUCHE);
        if level >= 7 {
            self.world.schedule(pos, COMPOSTER, 20, 0);
        }
    }

    fn held_id(&self, id: u32) -> Option<shared::items::Id> {
        self.clients.get(&id).and_then(|c| c.held())
    }

    /// Retire un objet de la pile tenue.
    pub(crate) fn consume_held(&mut self, id: u32) {
        if let Some(c) = self.clients.get_mut(&id) {
            // Le creatif ne depense rien (ItemStack.consume, hasInfiniteMaterials) : engrais, dechets du composteur...
            if c.mode == shared::rules::CREATIVE {
                return;
            }
            if let Some(st) = c.inv[c.sel] {
                c.inv[c.sel] = if st.n > 1 { Some(Stack { n: st.n - 1, ..st }) } else { None };
                c.kiroku.item(st.id, shared::kiroku::USED, 1);
                c.inv_dirty = true;
            }
        }
    }

    /// Use d'un cran l'outil tenu.
    pub(crate) fn wear_held(&mut self, id: u32) {
        let roll = self.rng.d();
        if let Some(c) = self.clients.get_mut(&id) {
            c.wear(1, roll);
        }
    }

    /// Clic droit lie a la ferme ou a la cuisine. Renvoie vrai s'il a ete traite.
    pub(crate) fn farm_use(&mut self, id: u32, pos: [i32; 3], _place: [i32; 3], b: B, m: u8) -> bool {
        let held = self.held_id(id);
        match b {
            // Cueillette : le theier garde ses branches et refera des pousses.
            // Cueillir un buisson de kokemomo d'age 2 ou 3 : 1 a 2 baies, une de plus a l'age 3 ; il revient a l'age 1
            // (SweetBerryBushBlock.useItemOn) ; pas mur, l'engrais passe d'abord.
            KOKEMOMO if m > 1 && !(m < 3 && held == Some(items::FERTILIZER)) => {
                let n = 1 + self.rng.range(0, 2) as u8 + (m == 3) as u8;
                self.world.set(pos, KOKEMOMO, 1);
                self.sound(pos, shared::proto::sound::BLOC, shared::proto::sound::BLOC_CUEILLETTE);
                self.drop_at_block(pos, Stack::new(items::KOKEMOMO_MI, n));
                return true;
            }
            TEA if m >= 3 => {
                let n = self.rng.range(2, 4) as u8;
                self.world.set(pos, TEA, 1);
                self.drop_at_block(pos, Stack::new(items::TEA_LEAF, n));
                return true;
            }
            // Cueillir les lanternes d'une liane hozuki (CaveVines.use), sauf accroupi un objet en main.
            HOZUKI | HOZUKI_PLANT if m & HOZUKI_LIT != 0 && !self.clients.get(&id).is_some_and(|c| c.sneaking && c.inv[c.sel].is_some()) => {
                self.world.set(pos, b, m & !HOZUKI_LIT);
                self.sound(pos, shared::proto::sound::BLOC, shared::proto::sound::BLOC_CUEILLETTE);
                self.drop_at_block(pos, Stack::new(items::HOZUKI_MI, 1));
                return true;
            }
            COMPOSTER => {
                if m >= 8 {
                    self.world.set(pos, COMPOSTER, 0);
                    self.sound(pos, shared::proto::sound::BLOC, shared::proto::sound::BLOC_COMPOST_VIDE);
                    self.drop_at_block(add(pos, [0, 1, 0]), Stack::new(items::FERTILIZER, 1));
                    return true;
                }
                let chance = held.map(items::compost_chance).unwrap_or(0.0);
                if chance <= 0.0 {
                    return false;
                }
                // Plein, il murit : il ne prend plus rien (ComposterBlock.useItemOn).
                if m == 7 {
                    return true;
                }
                self.consume_held(id);
                // Le premier dechet prend toujours ; au septieme cran, le compost murit en vingt ticks.
                if m == 0 || self.rng.d() < chance {
                    self.compost_to(pos, m + 1);
                } else {
                    self.sound(pos, shared::proto::sound::BLOC, shared::proto::sound::BLOC_COMPOST_RATE);
                }
                return true;
            }
            SMOKER => {
                self.world.furnaces.entry(pos).or_default();
                self.open_window(id, Win::Furnace(pos));
                return true;
            }
            // Le foyer irori allume : quatre aliments au plus, que le mode creatif ne depense pas
            // (CampfireBlock.useItemOn, CampfireBlockEntity.placeFood).
            _ if shared::tamashii::is_irori(b) && m & 1 == 1 => {
                let Some((st, creative)) = self.clients.get(&id).and_then(|c| c.inv[c.sel].map(|s| (s, c.mode == shared::rules::CREATIVE))).filter(|(s, _)| craft::grills(s.id)) else { return false };
                let grid = self.world.irori.entry(pos).or_default();
                if grid.len() >= 4 {
                    return false;
                }
                grid.push((Stack { n: 1, ..st }, 0.0));
                if !creative {
                    self.consume_held(id);
                }
                return true;
            }
            _ => {}
        }
        match held {
            // Les umi-hotaru dans l'eau, sur un bloc de corail : quatre, et d'autres semees autour.
            Some(items::FERTILIZER) if shared::umihotaru::of(b, m).is_some_and(|(_, wet)| shared::umihotaru::fertile(wet, self.world.get(add(pos, [0, -1, 0])).map_or(AIR, |x| x.0))) => {
                self.umihotaru_bonemeal(pos);
                self.consume_held(id);
                self.fertilizer_puffs(pos);
                true
            }
            Some(shared::apport::COMPOST) => self.composter(id, pos),
            Some(items::FERTILIZER) => {
                // Sur un amamo, il grandit ; sous l'eau, l'engrais fait pousser l'amamo alentour.
                let done = if blocks::is_amamo(b, m) {
                    self.grow_amamo(pos)
                } else {
                    let magie = self.clients.get(&id).is_some_and(|c| c.mode == shared::rules::CREATIVE);
                    let pris = if magie { self.fertilize(pos, b, m) } else { self.engraisser(pos, b, m) };
                    pris || self.grow_sea_plants(add(pos, [0, 1, 0]))
                };
                if done {
                    self.consume_held(id);
                    self.fertilizer_puffs(pos);
                    return true;
                }
                false
            }
            _ => false,
        }
    }

    /// EPICUBE_DEMO=fleurs : devant le joueur, les seize petites fleurs et le lycoris ; derriere, les cinq grandes
    /// fleurs, les petales et les nobana de un a quatre ; un auvent de pierre ou pendent des kusudama ; un saboten
    /// fleuri sur du sable.
    pub(crate) fn demo_flowers(&mut self) {
        use shared::flowers as f;
        let o = [self.spawn[0].floor() as i32 - 8, self.spawn[1].floor() as i32 - 2, self.spawn[2].floor() as i32 + 3];
        for z in -6..=12 {
            for x in -4..=22 {
                let p = [o[0] + x, o[1] - 1, o[2] + z];
                self.world.ensure((p[0] >> 4, p[2] >> 4));
                self.world.set(p, GRASS, 0);
                for dy in 0..8 {
                    self.world.set([p[0], o[1] + dy, p[2]], AIR, 0);
                }
            }
        }
        for (k, b) in std::iter::once(FLOWER).chain(f::START..f::START + f::COUNT as B).enumerate() {
            self.world.set([o[0] + k as i32, o[1], o[2] + 2], b, 0);
        }
        for (k, b) in f::TALL.into_iter().enumerate() {
            let p = [o[0] + 2 * k as i32, o[1], o[2] + 5];
            self.world.set(p, b, 0);
            self.world.set([p[0], p[1] + 1, p[2]], b, f::UPPER);
        }
        for n in 0..4u8 {
            self.world.set([o[0] + 11 + n as i32, o[1], o[2] + 5], f::HANABIRA, n | 2 << 2);
            self.world.set([o[0] + 11 + n as i32, o[1], o[2] + 6], f::NOBANA, n | 2 << 2);
        }
        for x in 0..4 {
            self.world.set([o[0] + 2 + x, o[1] + 3, o[2] + 8], STONE, 0);
            if x % 2 == 0 {
                self.world.set([o[0] + 2 + x, o[1] + 2, o[2] + 8], f::KUSUDAMA, 0);
            }
        }
        self.world.set([o[0] + 9, o[1] - 1, o[2] + 8], SAND, 0);
        self.world.set([o[0] + 9, o[1], o[2] + 8], CACTUS, 0);
        self.world.set([o[0] + 9, o[1] + 1, o[2] + 8], CACTUS_FLOWER, 0);
        self.world.updates.clear();
        self.spawn = [o[0] as f64 + 8.5, o[1] as f64, o[2] as f64 - 2.5];
    }

    /// Pour les photos (EPICUBE_DEMO=cultures) : devant le joueur, un champ irrigue ; au premier rang, le kabu a ses
    /// quatre ages ; au second, le riz, le daikon et le soja murs ; devant, les tiges de suika et de kabocha.
    pub(crate) fn demo_cultures(&mut self) {
        let o = [self.spawn[0].floor() as i32, self.spawn[1].floor() as i32 - 2, self.spawn[2].floor() as i32 + 3];
        for z in -6..=12 {
            for x in -10..=10 {
                let p = [o[0] + x, o[1] - 1, o[2] + z];
                self.world.ensure((p[0] >> 4, p[2] >> 4));
                self.world.set(p, GRASS, 0);
                for dy in 0..20 {
                    self.world.set([p[0], o[1] + dy, p[2]], AIR, 0);
                }
            }
        }
        for x in -5..=5 {
            for (z, row) in [(4, 0), (6, 1)] {
                let p = [o[0] + x, o[1], o[2] + z];
                self.world.set([p[0], p[1] - 1, p[2]], FARMLAND, 7);
                let (b, m) = if row == 0 {
                    (KABU, crop_meta(((x + 5) / 3).min(3) as u8))
                } else {
                    ([WHEAT, CARROT, SOY][((x + 5) / 4) as usize], crop_meta(CROP_RIPE))
                };
                self.world.set(p, b, m);
            }
            self.world.set([o[0] + x, o[1] - 1, o[2] + 5], WATER, 0);
        }
        // Des buissons de kokemomo, d'age 0 a 3.
        for age in 0..4 {
            self.world.set([o[0] - 1 + age, o[1], o[2] + 2], KOKEMOMO, age as u8);
        }
        // Plus loin, les cultures anciennes, a tous leurs ages.
        for (dx, b, m) in [(-4, KAGARI_NAE, 0), (-3, KAGARI_NAE, 1), (-2, UTSUBO_NAE, 0), (-1, UTSUBO_NAE, 1), (0, UTSUBO_NAE, 2), (1, UTSUBO_NAE, 3), (2, UTSUBO_NAE, 4)] {
            let p = [o[0] + dx, o[1], o[2] + 8];
            self.world.set([p[0], p[1] - 1, p[2]], FARMLAND, 7);
            self.world.set(p, b, m);
            if b == UTSUBO_NAE && m >= UTSUBO_DOUBLE {
                self.world.set([p[0], p[1] + 1, p[2]], b, m | DOOR_UPPER);
            }
        }
        self.world.set([o[0] - 5, o[1], o[2] + 8], shared::flowers::KAGARIBIBANA, 0);
        self.world.set([o[0] - 5, o[1] - 1, o[2] + 8], FARMLAND, 7);
        // Devant, des tiges de suika et de kabocha : jeunes, mures, accrochees a leur fruit.
        for (k, stem) in [SUIKA_STEM, STEM].into_iter().enumerate() {
            let x = o[0] - 5 + 6 * k as i32;
            for (dx, m) in [(0, crop_meta(2)), (1, crop_meta(CROP_RIPE)), (2, attached_meta(2)), (3, attached_meta(2))] {
                let p = [x + dx, o[1], o[2]];
                self.world.set([p[0], p[1] - 1, p[2]], FARMLAND, 7);
                self.world.set(p, stem, m);
                if stem_dir(m).is_some() {
                    self.world.set([p[0], p[1], p[2] + 1], stem_fruit(stem), 0);
                }
            }
        }
        self.time = 0.3;
        self.world.updates.clear();
    }

    /// G26 : les etoiles vertes de l'engrais qui a pris (BoneMealItem, evenement 1505 : quinze dans la case).
    pub(crate) fn fertilizer_puffs(&self, pos: [i32; 3]) {
        self.puffs("content", [pos[0] as f64 + 0.5, pos[1] as f64 + 0.5, pos[2] as f64 + 0.5], [0.3, 0.3, 0.3], 0.0, 15);
    }

    /// L'engrais fait pousser d'un coup ce qui prendrait des minutes.
    pub(crate) fn fertilize(&mut self, pos: [i32; 3], b: B, m: u8) -> bool {
        // Les champignons, les mousses, la roche et les lianes de Yomi (voir `yomi`).
        if let Some(took) = self.yomi_fertilize(pos, b, m) {
            return took;
        }
        // S8 : sur une culture suivie, l'engrais nourrit vraiment la terre ; il ne hate plus rien par lui-meme. (Le the,
        // l'airelle et la canne ne sont pas suivis : ils gardent la regle d'avant.)
        let terre = [pos[0], pos[1] - 1, pos[2]];
        if self.vrai_vivant() && self.world.champs.get(&terre).is_some_and(|c| c.plante.is_some()) {
            return self.engrais_vivant(terre);
        }
        // L'engrais hate une culture, il ne sauve pas celle dont la terre ne veut pas.
        if matches!(b, WHEAT | CARROT | SOY | STEM | SUIKA_STEM | KABU | TEA | KOKEMOMO) && self.terre_refuse(pos, b).is_some() {
            return false;
        }
        match b {
            _ if shared::apport::agee(b) => {
                if m & 3 >= shared::usa::plantes::MUR || self.terre_refuse(pos, b).is_some() {
                    return false;
                }
                self.world.set(pos, b, (m & 3) + 1);
            }
            _ if shared::apport::culture_de(b) => {
                let gain = self.rng.range(2, 6) as u8;
                if self.terre_refuse(pos, b).is_some() || !self.champ_grandit(pos, gain) {
                    return false;
                }
            }
            // Comme la poudre d'os : 2 a 5 stades d'un coup.
            WHEAT | CARROT | SOY | STEM | SUIKA_STEM if crop_stage(m) < CROP_RIPE => {
                let gain = self.rng.range(2, 6) as u8;
                self.world.set(pos, b, crop_meta(crop_stage(m) + gain));
            }
            // Le kabu : 2 a 5 divise par 3, soit un age de plus trois fois sur quatre (BeetrootBlock).
            KABU if crop_stage(m) < KABU_RIPE => {
                let gain = self.rng.range(2, 6) as u8 / 3;
                self.world.set(pos, b, crop_meta((crop_stage(m) + gain).min(KABU_RIPE)));
            }
            TEA | KOKEMOMO if m < 3 => {
                self.world.set(pos, b, m + 1);
            }
            // Les cultures anciennes : un age par dose ; on peut viser le haut de la pousse d'utsubokazura.
            KAGARI_NAE => return self.grow_ancient(pos),
            UTSUBO_NAE => return self.grow_ancient(if m & DOOR_UPPER != 0 { add(pos, [0, -1, 0]) } else { pos }),
            // Le petit saru-no-koshikake devient grand.
            SARU if !shared::saru::big(m) => {
                self.world.set(pos, b, m | shared::saru::BIG);
            }
            // Un champignon devient geant 4 fois sur 10 (MushroomBlock.isBonemealSuccess) ; la poudre part toujours.
            SHIITAKE | BENITENGU => {
                if self.rng.f() < 0.4 {
                    self.grow_mushroom(pos, b);
                }
            }
            // Les herbes, la fougere et l'herbe seche grandissent : en deux blocs s'il y a de l'air au-dessus
            // (TallGrassBlock.performBonemeal), d'un coup pour l'herbe seche (ShortDryGrassBlock).
            _ if shared::kusa::grown(b).is_some() => {
                let Some(big) = shared::kusa::grown(b) else { return false };
                if shared::kusa::double(big) {
                    let below = self.world.get(add(pos, [0, -1, 0])).map_or(AIR, |x| x.0);
                    if !self.world.get(add(pos, [0, 1, 0])).is_some_and(|x| x.0 == AIR) || !shared::kusa::holds(big, below) {
                        return false;
                    }
                    self.world.set(pos, big, 0);
                    self.world.set(add(pos, [0, 1, 0]), big, shared::flowers::UPPER);
                } else {
                    self.world.set(pos, big, 0);
                }
            }
            // Le sasa, le hotarubukuro et la haute herbe seche essaiment a cote (findSpreadableNeighbourPos).
            _ if shared::kusa::spreads(b).is_some() => {
                let Some(seed) = shared::kusa::spreads(b) else { return false };
                let world = &self.world;
                let Some(q) = shared::kusa::neighbour(&|q| world.get(q).map_or(STONE, |x| x.0), pos, seed, &mut self.rng) else { return false };
                self.world.set(q, seed, 0);
            }
            // Le lichen gagne une face, dans sa case ou a cote (GlowLichenBlock.performBonemeal).
            HOTARU => {
                let get = |q: [i32; 3]| self.world.get(q).unwrap_or((STONE, 0));
                if !shared::hotaru::can_spread(&get, pos, m) {
                    return false;
                }
                if let Some((q, n)) = shared::hotaru::spread(&get, pos, m, &mut self.rng) {
                    self.world.set(q, HOTARU, n);
                }
            }
            // La mousse s'etend autour d'elle, si l'air est libre au-dessus (MossBlock.performBonemeal).
            MOSS if self.world.get(add(pos, [0, 1, 0])).is_some_and(|x| x.0 == AIR) => {
                self.moss_patch(add(pos, [0, 1, 0]));
            }
            // La haigoke s'etend comme la mousse ; le tapis du bas se coiffe d'un tapis du haut contre tous ses murs ;
            // la pendante s'allonge d'un bloc (pale_moss, MossyCarpetBlock et HangingMossBlock.performBonemeal).
            HAIGOKE if self.world.get(add(pos, [0, 1, 0])).is_some_and(|x| x.0 == AIR) => {
                self.haigoke_patch(add(pos, [0, 1, 0]));
            }
            HAIGOKE_SHIKI => {
                if !self.haigoke_topper(pos, m, true) {
                    return false;
                }
            }
            HAIGOKE_TARE => {
                let mut tip = pos;
                while self.world.get(add(tip, [0, -1, 0])).is_some_and(|x| x.0 == HAIGOKE_TARE) {
                    tip = add(tip, [0, -1, 0]);
                }
                let below = add(tip, [0, -1, 0]);
                if !self.world.get(below).is_some_and(|x| x.0 == AIR) {
                    return false;
                }
                self.world.set(tip, HAIGOKE_TARE, 0);
                self.world.set(below, HAIGOKE_TARE, 1);
            }
            // Le satsuki devient un arbre 45 fois sur 100, sauf sous l'eau (AzaleaBlock.isBonemealSuccess).
            SATSUKI | SATSUKI_HANA => {
                if self.world.get(add(pos, [0, 1, 0])).is_some_and(|x| x.0 == WATER) {
                    return false;
                }
                if self.rng.f() < 0.45 {
                    self.grow_satsuki(pos);
                }
            }
            // La cabosse de kakao passe a l'age suivant (CocoaBlock.performBonemeal).
            KAKAO if shared::kakao::age(m) < shared::kakao::AGE_MAX => {
                self.world.set(pos, b, shared::kakao::meta(shared::kakao::dir(m), shared::kakao::age(m) + 1));
            }
            // Le fuki devient un akita-buki de 2 a 5 de haut (SmallDripleafBlock.performBonemeal).
            FUKI => {
                let base = if m & DOOR_UPPER != 0 { add(pos, [0, -1, 0]) } else { pos };
                self.grow_akitabuki(base, shared::fuki::dir(m));
            }
            // L'akita-buki s'allonge d'un bloc s'il y a de l'air ou de l'eau sur sa feuille (BigDripleafBlock et
            // BigDripleafStemBlock.performBonemeal).
            AKITABUKI | AKITABUKI_E => {
                let mut head = pos;
                while self.world.get(head).is_some_and(|x| x.0 == AKITABUKI_E) {
                    head = add(head, [0, 1, 0]);
                }
                let Some((AKITABUKI, hm)) = self.world.get(head) else { return false };
                let above = add(head, [0, 1, 0]);
                if above[1] >= self.world.plafond() || !self.world.get(above).is_some_and(|x| shared::fuki::room(x.0) && x.0 != FUKI) {
                    return false;
                }
                let d = shared::fuki::dir(hm);
                self.world.set(head, AKITABUKI_E, d);
                self.world.set(above, AKITABUKI, d);
            }
            // La pousse pendue grandit d'un age ; le feuillage de hirugi en fait pendre une, si l'air est libre dessous
            // (MangrovePropaguleBlock et MangroveLeavesBlock.performBonemeal).
            HIRUGI_TSURI if m < shared::hirugi::RIPE => {
                self.world.set(pos, b, m + 1);
            }
            _ if b == shared::hirugi::leaves() => {
                let below = add(pos, [0, -1, 0]);
                if !self.world.get(below).is_some_and(|x| x.0 == AIR) {
                    return false;
                }
                self.world.set(below, HIRUGI_TSURI, 0);
            }
            // La terre nebari fait pendre des racines dessous, dans l'air (RootedDirtBlock.performBonemeal).
            NE_TSUCHI => {
                let below = add(pos, [0, -1, 0]);
                if !self.world.get(below).is_some_and(|x| x.0 == AIR) {
                    return false;
                }
                self.world.set(below, HIGENE, 0);
            }
            // La liane hozuki murit d'un coup (CaveVinesBlock.performBonemeal).
            HOZUKI | HOZUKI_PLANT if m & HOZUKI_LIT == 0 => {
                self.world.set(pos, b, m | HOZUKI_LIT);
            }
            // Une chance sur 0,45 de faire avancer la pousse d'une etape (deux avant l'arbre).
            _ if shared::woods::is_sapling(b) => {
                if self.rng.d() < 0.45 {
                    self.advance_tree(pos, m);
                }
            }
            // La pousse de bambou sort sa tige, s'il y a de la place.
            TAKENOKO => {
                if self.world.get(add(pos, [0, 1, 0])).is_some_and(|x| x.0 == AIR) {
                    self.grow_takenoko(pos);
                    return true;
                }
                return false;
            }
            // Une ou deux tiges, tant que la colonne fait moins de 16 et que son sommet n'est pas arrete.
            BAMBOO => {
                let mut top = pos;
                while self.world.get(add(top, [0, 1, 0])).is_some_and(|x| x.0 == BAMBOO) {
                    top = add(top, [0, 1, 0]);
                }
                let mut tall = self.bamboo_below(top) + 1;
                let mut grown = false;
                for _ in 0..self.rng.range(1, 3) {
                    let stopped = self.world.get(top).is_some_and(|(_, tm)| tm & BAMBOO_STOP != 0);
                    if tall >= 16 || stopped || !self.world.get(add(top, [0, 1, 0])).is_some_and(|x| x.0 == AIR) {
                        break;
                    }
                    self.grow_bamboo(top, tall);
                    top = add(top, [0, 1, 0]);
                    tall += 1;
                    grown = true;
                }
                return grown;
            }
            // Une grande fleur en donne une de plus, a cote (TallFlowerBlock.performBonemeal).
            // L'utsubokazura, venue d'une graine ancienne, ne se multiplie pas (PitcherCropBlock).
            _ if shared::flowers::tall(b) && b != shared::flowers::UTSUBOKAZURA => {
                self.spawn_drop(Vec3::new(pos[0] as f64 + 0.5, pos[1] as f64 + 0.5, pos[2] as f64 + 0.5), Vec3::ZERO, Stack::new(b, 1), 0.5);
            }
            // Les petales de sakura et les nobana : un de plus, ou, a quatre, un objet (FlowerBedBlock.performBonemeal).
            _ if shared::flowers::petals(b) => {
                if shared::flowers::petal_count(m) < 4 {
                    self.world.set(pos, b, m + 1);
                } else {
                    self.spawn_drop(Vec3::new(pos[0] as f64 + 0.5, pos[1] as f64 + 0.2, pos[2] as f64 + 0.5), Vec3::ZERO, Stack::new(b, 1), 0.5);
                }
            }
            // Comme GrassBlock.performBonemeal : 128 marches au hasard depuis la case du dessus, d'autant plus
            // longues qu'on avance, sur l'herbe ; une fleur une fois sur 8 (celle que les touffes du biome
            // choisiraient la ; aucune dans les dunes ni les volcans), sinon des herbes.
            GRASS => {
                let start = add(pos, [0, 1, 0]);
                'walk: for i in 0..128 {
                    let mut q = start;
                    for _ in 0..i / 16 {
                        let dy = (self.rng.range(0, 3) - 1) * self.rng.range(0, 3) / 2;
                        q = add(q, [self.rng.range(0, 3) - 1, dy, self.rng.range(0, 3) - 1]);
                        let under = self.world.get(add(q, [0, -1, 0])).map_or(AIR, |x| x.0);
                        let here = self.world.get(q).map_or(STONE, |x| x.0);
                        if under != GRASS || blocks::solid(here, 0) {
                            continue 'walk;
                        }
                    }
                    // Des herbes deja la grandissent une fois sur dix (GrassBlock.performBonemeal).
                    if self.world.get(q).is_some_and(|x| x.0 == TALLGRASS) && self.rng.range(0, 10) == 0 {
                        self.fertilize(q, TALLGRASS, 0);
                    }
                    if self.world.get(q).is_some_and(|x| x.0 == AIR) {
                        let (plant, meta) = if self.rng.range(0, 8) == 0 {
                            let kind = if shared::terre::jour(self.dim) { shared::flowers::bonemeal_here(self.world.graine(), q[0], q[2]) } else { Some(shared::flowers::Patch::Default) };
                            let Some(kind) = kind else { continue };
                            shared::flowers::pick(kind, self.world.graine(), q[0], q[2], 0, self.rng.next(), self.rng.next())
                        } else {
                            (TALLGRASS, 0)
                        };
                        self.world.set(q, plant, meta);
                    }
                }
            }
            _ => return false,
        }
        true
    }

    /// Canne a peche : un clic sur l'eau lance la ligne, un autre la remonte.
    /// Foyers irori : ce qui est pose sur un foyer allume cuit en son temps, sans combustible ; eteint, la
    /// cuisson s'arrete.
    pub(crate) fn tick_irori(&mut self) {
        if self.world.irori.is_empty() {
            return;
        }
        let mut done: Vec<([i32; 3], Stack)> = Vec::new();
        let mut cold: Vec<[i32; 3]> = Vec::new();
        let lit: HashSet<[i32; 3]> = self.world.irori.keys().copied().filter(|p| self.world.get(*p).is_some_and(|(b, m)| shared::tamashii::is_irori(b) && m & 1 == 1)).collect();
        let tous: Vec<[i32; 3]> = self.world.irori.keys().copied().collect();
        let vecu: HashMap<[i32; 3], f64> = tous.into_iter().map(|p| (p, self.poste_vit(p))).collect();
        for (pos, grid) in self.world.irori.iter_mut() {
            if !lit.contains(pos) {
                continue;
            }
            grid.retain_mut(|(st, t)| {
                *t += vecu.get(pos).copied().unwrap_or(0.0);
                let fait = *t >= shared::temps::cuisson(st.id);
                if fait {
                    done.push((*pos, Stack::new(craft::smelt(st.id).unwrap_or(st.id), 1)));
                }
                !fait
            });
            if grid.is_empty() {
                cold.push(*pos);
            }
        }
        for (pos, st) in done {
            self.drop_at_block(add(pos, [0, 1, 0]), st);
        }
        for pos in cold {
            self.world.irori.remove(&pos);
        }
    }

    /// Mange ou boit ce qui est tenu. Renvoie faux si ce n'est pas un aliment.
    pub(crate) fn eat(&mut self, id: u32) -> bool {
        let now = Instant::now();
        let roll = self.rng.d();
        let Some(c) = self.clients.get_mut(&id) else { return false };
        let Some(st) = c.inv[c.sel] else { return false };
        let Some((points, sat)) = items::meal(st.id) else { return false };
        // Le the et la peche celeste se prennent meme le ventre plein (comme le fruit de chorus).
        let tea = st.id == items::GREEN_TEA;
        // En creatif, on mange quand on veut, et rien ne s'use (comme dans Minecraft).
        let creative = c.mode == shared::rules::CREATIVE;
        // (Un vrai corps mange tant que son ventre a de la place : voir `organisme`.)
        if (c.hunger >= 20.0 && c.organisme.is_none() && !items::always_edible(st.id) && !creative) || now < c.next_eat {
            return true;
        }
        // Un vrai corps mange un vrai mets, s'il lui reste de la place (voir `organisme`).
        match if creative { None } else { Server::avaler(c, st.id) } {
            Some(true) => {}
            Some(false) => {
                c.next_eat = now + Duration::from_millis(1500);
                self.info(id, "Ton ventre est plein : laisse-le digérer");
                return true;
            }
            None => {
                c.hunger = (c.hunger + points).min(20.0);
                c.saturation = (c.saturation + sat).min(c.hunger);
            }
        }
        let (effects, chance) = items::food_effects(st.id);
        // Un repas dure 1,6 s (32 ticks) : le client tient le clic droit, le serveur refuse plus rapide.
        c.next_eat = now + Duration::from_millis((items::eat_time(st.id) * 906.0) as u64);
        if !creative {
            c.inv[c.sel] = if st.n > 1 {
                Some(Stack { n: st.n - 1, ..st })
            } else {
                items::leftover(st.id).map(|id| Stack::new(id, 1))
            };
            // Le bento du voyageur tient trois repas : sa parure compte ceux qui sont pris.
            if st.id == shared::apport::BENTO_VOYAGEUR && st.art < 2 {
                c.inv[c.sel] = Some(Stack { art: st.art + 1, ..st });
            }
            // Le miel en pile laisse son tokkuri dans le sac.
            if st.n > 1 && st.id == items::HACHIMITSU {
                let _ = items::add_to(&mut c.inv, Stack::new(items::TOKKURI, 1));
            }
        }
        c.inv_dirty = true;
        c.stats_dirty = true;
        if st.id == items::PEACH {
            self.blink(id);
        }
        // Le miel guerit le poison.
        if st.id == items::HACHIMITSU {
            if let Some(c) = self.clients.get_mut(&id) {
                c.effects.list.retain(|e| e.kind != shared::effects::POISON);
                c.effects_dirty = true;
            }
        }
        if roll < chance {
            for e in effects {
                self.give_effect(id, e);
            }
        }
        // L'ayashii-jiru donne l'effet de sa fleur (SuspiciousStewEffects).
        if let Some(e) = (st.id == items::AYASHI_JIRU).then(|| shared::ayashi::effect(st.art)).flatten() {
            self.give_effect(id, e);
        }
        self.avale(id, st.id);
        // Le lait chasse tous les effets.
        if st.id == items::MILK_BUCKET {
            self.clear_effects(id, None);
        }
        // Les larmes du squonk lavent de tout ce qui pese, et de cela seulement (lot V16).
        if st.id == shared::apport::LARMES_SQUONK {
            let pesent: Vec<u8> = self.clients.get(&id).map_or(vec![], |c| c.effects.list.iter().map(|e| e.kind).filter(|k| shared::effects::harmful(*k)).collect());
            for k in pesent {
                self.clear_effects(id, Some(k));
            }
        }
        // La fiole du mauvais presage : le Mauvais presage de sa force, pour 100 minutes (OminousBottleItem).
        if st.id == items::OMINOUS_BOTTLE {
            self.give_effect(id, shared::effects::Effect::new(shared::effects::BAD_OMEN, st.art.min(4) as u8, crate::mobs::raid::BOTTLE_TICKS));
        }
        if tea {
            // Le the vert chasse le poison, la faim et la nausee, puis requinque dix secondes
            // (regeneration I : un point toutes les 2,5 s).
            use shared::effects as fx;
            for k in [fx::POISON, fx::HUNGER, fx::NAUSEA] {
                self.clear_effects(id, Some(k));
            }
            self.give_effect(id, fx::Effect::new(fx::REGENERATION, 0, 200));
        }
        self.emaki_eat(id, st.id);
        true
    }
}

impl Server {
    /// Aide au developpement : EPICUBE_DEMO=ferme construit une ferme de demonstration devant le joueur.
    pub(crate) fn demo_farm(&mut self) {
        let o = [self.spawn[0].floor() as i32 - 6, self.spawn[1].floor() as i32 - 2, self.spawn[2].floor() as i32 + 3];
        let put = |srv: &mut Server, x: i32, dy: i32, z: i32, b: B, m: u8| {
            let p = [o[0] + x, o[1] + dy, o[2] + z];
            srv.world.ensure((p[0] >> 4, p[2] >> 4));
            srv.world.set(p, b, m);
            p
        };
        for z in -1..=11 {
            for x in -1..=13 {
                put(self, x, -1, z, GRASS, 0);
                for dy in 0..9 {
                    put(self, x, dy, z, AIR, 0);
                }
            }
        }
        // Quatre rangs de cultures, du semis a la recolte, de part et d'autre d'une rigole.
        for (row, crop) in [WHEAT, CARROT, SOY, STEM].into_iter().enumerate() {
            for stage in 0..4 {
                let (x, z) = (stage, if row < 2 { row as i32 } else { row as i32 + 1 });
                put(self, x, -1, z, FARMLAND, 0);
                put(self, x, 0, z, crop, stage as u8);
            }
        }
        for x in 0..4 {
            put(self, x, -1, 2, WATER, 0);
        }
        put(self, 4, 0, 4, KABOCHA, 0);
        // Theiers aux quatre stades, bambous, compost, gril, foyer.
        for stage in 0..4 {
            put(self, 6 + stage, 0, 0, TEA, stage as u8);
        }
        for (x, h) in [(6, 3), (7, 6), (8, 4)] {
            for dy in 0..h {
                put(self, x, dy, 3, BAMBOO, 0);
            }
        }
        put(self, 10, 0, 3, COMPOSTER, 0);
        put(self, 11, 0, 3, COMPOSTER, 4);
        put(self, 12, 0, 3, COMPOSTER, 8);
        put(self, 6, 0, 6, FURNACE, 0);
        let grill = put(self, 8, 0, 6, SMOKER, 0);
        let f = self.world.furnaces.entry(grill).or_default();
        f.input = Some(Stack::new(items::RAW_FISH, 8));
        f.fuel = Some(Stack::new(items::COAL, 4));
        let hearth = put(self, 10, 0, 6, IRORI, 1);
        self.world.irori.insert(hearth, vec![(Stack::new(items::RAW_BIRD, 1), 0.0)]);
        // Satokibi au bord de la rigole, cactus fleuri sur le sable, kama plein d'eau.
        put(self, 4, 0, 2, SATOKIBI, 0);
        put(self, 4, 1, 2, SATOKIBI, 0);
        put(self, 12, -1, 0, SAND, 0);
        put(self, 12, 0, 0, CACTUS, 0);
        put(self, 12, 1, 0, CACTUS, 0);
        put(self, 12, 2, 0, CACTUS_FLOWER, 0);
        put(self, 5, 0, 6, KAMA, 3);
        // Une su-bako pleine de miel, des fleurs, deux mitsubachi qui butinent.
        let hive = put(self, 12, 0, 6, BEEHIVE, blocks::hive_meta(1, 5));
        for x in 11..=13 {
            put(self, x, 0, 8, FLOWER, 0);
        }
        self.world.updates.clear();
        for k in 0..2 {
            let at = Vec3::new(o[0] as f64 + 11.5 + k as f64, o[1] as f64 + 1.4, o[2] as f64 + 7.5);
            self.spawn_mob(shared::mobs::BEE, at, 0.0, shared::mobs::max_hp(shared::mobs::BEE));
            if let Some(b) = self.mobs.last_mut() {
                b.bee.hive = Some(hive);
                b.bee.out = 600.0;
            }
        }
        for (kind, x) in [(shared::mobs::SHEEP, 2.5), (shared::mobs::CHICKEN, 5.5), (shared::mobs::COW, 9.5)] {
            let at = Vec3::new(o[0] as f64 + x, o[1] as f64, o[2] as f64 + 9.5);
            self.spawn_mob(kind, at, 0.0, shared::mobs::max_hp(kind));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lab() -> (Server, [i32; 3]) {
        let mut srv = Server::new(7, None);
        // Ces essais mesurent l'ancienne regle des stades, celle de Minecraft, qui reste le repli de `vrai_vivant`
        // (la vraie terre et les vraies cultures ont leurs essais dans `terroir`).
        srv.game.0[shared::gamerules::VRAI_VIVANT] = 0;
        srv.world.ensure((0, 0));
        for dz in -6..=6 {
            for dx in -6..=6 {
                srv.world.set([8 + dx, 300, 8 + dz], DIRT, 0);
                for dy in 1..=14 {
                    srv.world.set([8 + dx, 300 + dy, 8 + dz], AIR, 0);
                }
            }
        }
        srv.world.updates.clear();
        (srv, [8, 301, 8])
    }

    fn player(srv: &mut Server, pos: [i32; 3], held: Option<Stack>) -> Receiver<ServerMsg> {
        let (tx, rx) = mpsc::channel();
        let mut c = Client::new(tx, [pos[0] as f64 + 0.5, pos[1] as f64, pos[2] as f64 + 0.5]);
        c.ready = true;
        c.inv[0] = held;
        srv.clients.insert(1, c);
        rx
    }

    fn meta(srv: &Server, p: [i32; 3]) -> u8 {
        srv.world.get(p).map(|x| x.1).unwrap_or(0)
    }

    /// Les regles de Minecraft 26.3 : marcher ne coute rien, courir 0,1 par bloc, sauter 0,05 (0,2 en
    /// courant) ; le soin rapide rend min(saturation, 6) / 6 point toutes les 0,5 s ; le souffle dure 15 s.
    #[test]
    fn hunger_heal_and_breath_follow_minecraft() {
        let (mut srv, c) = lab();
        let _rx = player(&mut srv, c, None);
        let step = |srv: &mut Server, dx: f64| {
            let v = srv.clients.get_mut(&1).unwrap();
            v.pos[0] += dx;
            v.on_ground = true;
            srv.tick_survival();
        };
        let set = |srv: &mut Server, f: &dyn Fn(&mut Client)| f(srv.clients.get_mut(&1).unwrap());
        set(&mut srv, &|v| (v.exhaustion, v.hp) = (0.0, 20.0));
        for _ in 0..10 {
            step(&mut srv, 0.2);
        }
        assert_eq!(srv.clients[&1].exhaustion, 0.0, "marcher ne coute rien");
        srv.on_msg(1, ClientMsg::Sprint(true));
        for _ in 0..10 {
            step(&mut srv, 0.25);
        }
        assert!((srv.clients[&1].exhaustion - 0.25).abs() < 1e-9, "courir : 0,1 par bloc");
        srv.on_msg(1, ClientMsg::Jump);
        assert!((srv.clients[&1].exhaustion - 0.45).abs() < 1e-9, "saut en courant : 0,2");
        srv.on_msg(1, ClientMsg::Sprint(false));
        srv.on_msg(1, ClientMsg::Jump);
        assert!((srv.clients[&1].exhaustion - 0.5).abs() < 1e-9, "saut : 0,05");
        // Ventre presque vide : on ne court pas.
        set(&mut srv, &|v| v.hunger = 6.0);
        srv.on_msg(1, ClientMsg::Sprint(true));
        assert!(!srv.clients[&1].sprinting);

        // Soin rapide : 3 de saturation, 10 ticks -> un demi-point, pour 3 de fatigue.
        set(&mut srv, &|v| (v.hp, v.hunger, v.saturation, v.exhaustion, v.regen_t) = (10.0, 20.0, 3.0, 0.0, 0.0));
        for _ in 0..10 {
            srv.tick_survival();
        }
        let v = &srv.clients[&1];
        assert!((v.hp - 10.5).abs() < 1e-9 && (v.exhaustion - 3.0).abs() < 1e-9, "{} {}", v.hp, v.exhaustion);

        // Souffle : la tete sous l'eau, il reste des bulles a 14 s, plus aucune a 15 s.
        let p = srv.clients[&1].pos;
        let head = [p[0].floor() as i32, (p[1] + 1.62).floor() as i32, p[2].floor() as i32];
        srv.world.set(head, shared::blocks::WATER, 0);
        set(&mut srv, &|v| (v.air, v.hp) = (10.0, 20.0));
        for _ in 0..(14 * 20) {
            srv.tick_survival();
        }
        assert!(srv.clients[&1].air > 0.0 && srv.clients[&1].hp == 20.0);
        for _ in 0..(20 + 25) {
            srv.tick_survival();
        }
        assert!(srv.clients[&1].hp < 20.0, "la noyade commence apres 15 s");
    }

    #[test]
    fn growth_depends_on_water_and_rows() {
        let (mut srv, c) = lab();
        srv.temps.hasard = Some(shared::temps::STADE);
        let soil = [c[0], c[1] - 1, c[2]];
        // Terre labouree seche, isolee : le pire cas.
        srv.world.set(soil, FARMLAND, 0);
        srv.world.set(c, WHEAT, 0);
        let dry = srv.growth_chance(c, WHEAT);
        assert!((dry - 1.0 / 13.0).abs() < 1e-4, "seche et seule (2 points) : 1 chance sur 13, obtenu {dry}");
        // Champ entier, humide : le meilleur cas sans voisins de la meme culture. L'eau a 4 blocs humecte la
        // terre au premier tick aleatoire (humidite 7).
        for dz in -1..=1 {
            for dx in -1..=1 {
                srv.world.set([soil[0] + dx, soil[1], soil[2] + dz], FARMLAND, 0);
            }
        }
        srv.world.set([soil[0] + 3, soil[1], soil[2]], WATER, 0);
        assert!((srv.growth_chance(c, WHEAT) - 1.0 / 7.0).abs() < 1e-4, "champ encore sec (4 points) : 1 chance sur 7, l'eau ne compte qu'une fois la terre humide");
        for dz in -1..=1 {
            for dx in -1..=1 {
                srv.random_tick([soil[0] + dx, soil[1], soil[2] + dz]);
            }
        }
        assert_eq!(meta(&srv, soil), 7, "humidite 7 pres de l'eau");
        let best = srv.growth_chance(c, WHEAT);
        assert!((best - 1.0 / 3.0).abs() < 1e-4, "irrigue et entoure : 1 chance sur 3, obtenu {best}");
        // La meme culture en diagonale gene : la vitesse est divisee.
        srv.world.set([c[0] + 1, c[1], c[2] + 1], WHEAT, 0);
        let crowded = srv.growth_chance(c, WHEAT);
        assert!(crowded < best, "serre : {crowded}");
        // En rangs alternes avec une autre culture, pas de gene.
        srv.world.set([c[0] + 1, c[1], c[2] + 1], AIR, 0);
        srv.world.set([c[0] + 1, c[1], c[2]], SOY, 0);
        assert!((srv.growth_chance(c, WHEAT) - best).abs() < 1e-4);

        // A force de ticks, le riz murit ; il ne depasse jamais le dernier stade (7, comme Minecraft).
        for _ in 0..800 {
            srv.random_tick(c);
        }
        assert_eq!(crop_stage(meta(&srv, c)), CROP_RIPE);
    }

    /// D6g : le kabu (la betterave) a quatre ages ; il ne tente sa chance que deux fois sur trois, et l'engrais ne
    /// le fait avancer que d'un age, trois fois sur quatre.
    #[test]
    fn kabu_grows_in_four_ages() {
        let (mut srv, c) = lab();
        srv.temps.hasard = Some(shared::temps::STADE / 3.0);
        srv.world.set([c[0], c[1] - 1, c[2]], FARMLAND, 7);
        srv.world.set([c[0] + 3, c[1] - 1, c[2]], WATER, 0);
        let chance = srv.growth_chance(c, KABU);
        let (mut grew, n) = (0, 6000);
        for _ in 0..n {
            srv.world.set(c, KABU, crop_meta(0));
            srv.random_tick(c);
            grew += (crop_stage(meta(&srv, c)) == 1) as u32;
        }
        let rate = grew as f64 / n as f64;
        // Un tiers de stade par tirage dans la meilleure terre : une fois, et une seule.
        assert!((rate - chance * (-chance).exp()).abs() < 0.03, "{rate} pour {chance}");
        // Il ne depasse jamais son age 3.
        for _ in 0..600 {
            srv.random_tick(c);
        }
        assert_eq!(crop_stage(meta(&srv, c)), KABU_RIPE);
        let mut plus = 0;
        for _ in 0..2000 {
            srv.world.set(c, KABU, crop_meta(1));
            assert!(srv.fertilize(c, KABU, crop_meta(1)));
            let st = crop_stage(meta(&srv, c));
            assert!(st == 1 || st == 2, "{st}");
            plus += (st == 2) as u32;
        }
        assert!((1420..1580).contains(&plus), "{plus}");
        // Le buisson de kokemomo : l'engrais l'avance d'un age ; cueilli a l'age 3, 2 a 3 baies, et il revient a 1.
        let bush = [c[0] - 3, c[1], c[2] - 3];
        srv.world.set([bush[0], bush[1] - 1, bush[2]], GRASS, 0);
        srv.world.set(bush, KOKEMOMO, 1);
        assert!(srv.fertilize(bush, KOKEMOMO, 1));
        assert_eq!(meta(&srv, bush), 2);
        let _rx = player(&mut srv, [bush[0] + 1, bush[1], bush[2]], None);
        srv.world.set(bush, KOKEMOMO, 3);
        srv.drops.clear();
        assert!(srv.farm_use(1, bush, bush, KOKEMOMO, 3));
        assert_eq!(meta(&srv, bush), 1);
        let n: u32 = srv.drops.iter().filter(|d| d.stack.id == items::KOKEMOMO_MI).map(|d| d.stack.n as u32).sum();
        assert!((2..=3).contains(&n), "{n}");
        assert!(!srv.farm_use(1, bush, bush, KOKEMOMO, 1), "pas mur : rien a cueillir");
        // Mur, il n'en veut plus ; sans terre labouree, il tombe.
        assert!(!srv.fertilize(c, KABU, crop_meta(KABU_RIPE)));
        assert!(srv.plant_holds(c, KABU) == Some(true));
        srv.world.set([c[0], c[1] - 1, c[2]], DIRT, 0);
        assert!(srv.plant_holds(c, KABU) == Some(false));
    }

    /// D6g : la pousse de kagaribibana s'ouvre en kagaribibana a sa troisieme etape ; la pousse d'utsubokazura monte
    /// sur deux blocs a l'age 3, s'il y a de l'air, et rend la plante mure ; casser son haut abat son bas.
    #[test]
    fn ancient_crops_grow_into_their_flowers() {
        let (mut srv, c) = lab();
        srv.temps.hasard = Some(shared::temps::STADE);
        srv.world.set([c[0], c[1] - 1, c[2]], FARMLAND, 7);
        srv.world.set([c[0] + 2, c[1] - 1, c[2]], WATER, 0);
        srv.world.set(c, KAGARI_NAE, 0);
        for _ in 0..800 {
            srv.random_tick(c);
        }
        assert_eq!(srv.world.get(c), Some((shared::flowers::KAGARIBIBANA, 0)));
        srv.react(c);
        assert_eq!(srv.world.get(c).map(|x| x.0), Some(shared::flowers::KAGARIBIBANA), "la fleur tient sur la terre labouree");
        // L'engrais : un age par dose.
        srv.world.set(c, KAGARI_NAE, 0);
        assert!(srv.fertilize(c, KAGARI_NAE, 0));
        assert_eq!(srv.world.get(c), Some((KAGARI_NAE, 1)));
        // La pousse d'utsubokazura : sous un plafond, elle s'arrete a l'age 2.
        let u = [c[0] - 3, c[1], c[2]];
        srv.world.set([u[0], u[1] - 1, u[2]], FARMLAND, 7);
        srv.world.set(u, UTSUBO_NAE, 0);
        srv.world.set([u[0], u[1] + 1, u[2]], STONE, 0);
        for _ in 0..800 {
            srv.random_tick(u);
        }
        assert_eq!(srv.world.get(u), Some((UTSUBO_NAE, 2)));
        assert!(!srv.fertilize(u, UTSUBO_NAE, 2));
        srv.world.set([u[0], u[1] + 1, u[2]], AIR, 0);
        for _ in 0..800 {
            srv.random_tick(u);
        }
        assert_eq!(srv.world.get(u), Some((UTSUBO_NAE, UTSUBO_RIPE)));
        assert_eq!(srv.world.get([u[0], u[1] + 1, u[2]]), Some((UTSUBO_NAE, UTSUBO_RIPE | DOOR_UPPER)));
        // Son haut casse : le bas tombe et rend la plante.
        srv.drops.clear();
        srv.world.set([u[0], u[1] + 1, u[2]], AIR, 0);
        srv.react(u);
        assert_eq!(srv.world.get(u).map(|x| x.0), Some(AIR));
        assert!(srv.drops.iter().any(|d| d.stack.id == shared::flowers::UTSUBOKAZURA as shared::items::Id));
        // Le haut seul ne tient pas.
        srv.world.set([u[0], u[1] + 1, u[2]], UTSUBO_NAE, 3 | DOOR_UPPER);
        srv.react([u[0], u[1] + 1, u[2]]);
        assert_eq!(srv.world.get([u[0], u[1] + 1, u[2]]).map(|x| x.0), Some(AIR));
    }

    /// D6g : la tige de suika fait naitre la suika a cote, s'y accroche et n'en fait plus d'autre ; la suika cueillie,
    /// la tige se redresse, mure, et recommence.
    #[test]
    fn stems_hold_their_fruit() {
        use shared::signal::DIRS4;
        let (mut srv, c) = lab();
        srv.world.set([c[0], c[1] - 1, c[2]], FARMLAND, 7);
        srv.world.set([c[0] + 2, c[1] - 1, c[2] + 2], WATER, 0);
        for d in DIRS4 {
            srv.world.set(add([c[0], c[1] - 1, c[2]], d), DIRT, 0);
        }
        srv.world.set(c, SUIKA_STEM, crop_meta(0));
        for _ in 0..4000 {
            srv.random_tick(c);
        }
        let m = meta(&srv, c);
        let d = stem_dir(m).expect("une tige accrochee");
        let fruit = add(c, DIRS4[d]);
        assert_eq!(srv.world.get(fruit).map(|x| x.0), Some(SUIKA));
        let fruits = |srv: &Server| DIRS4.iter().filter(|q| srv.world.get(add(c, **q)).is_some_and(|x| x.0 == SUIKA)).count();
        assert_eq!(fruits(&srv), 1, "une seule suika par tige");
        // Cueillie : la tige se redresse, mure.
        srv.world.set(fruit, AIR, 0);
        srv.react(c);
        assert_eq!(meta(&srv, c), crop_meta(CROP_RIPE));
        assert!(!srv.fertilize(c, SUIKA_STEM, meta(&srv, c)), "l'engrais n'avance pas une tige mure");
        // Sous une tige, la pierre n'accueille pas de fruit.
        let s2 = [c[0] - 4, c[1], c[2] - 4];
        srv.world.set([s2[0], s2[1] - 1, s2[2]], FARMLAND, 7);
        for d in DIRS4 {
            srv.world.set(add([s2[0], s2[1] - 1, s2[2]], d), STONE, 0);
        }
        srv.world.set(s2, STEM, crop_meta(CROP_RIPE));
        for _ in 0..500 {
            srv.random_tick(s2);
        }
        assert_eq!(meta(&srv, s2), crop_meta(CROP_RIPE));
    }

    #[test]
    fn stem_bamboo_and_tea() {
        let (mut srv, c) = lab();
        srv.temps.hasard = Some(shared::temps::STADE);
        // Tige de kabocha : mure, elle pose une courge a cote et s'arrete la.
        let soil = [c[0], c[1] - 1, c[2]];
        srv.world.set(soil, FARMLAND, 0);
        srv.world.set([soil[0] + 2, soil[1], soil[2]], WATER, 0);
        srv.world.set(c, STEM, 0);
        for _ in 0..3000 {
            srv.random_tick(c);
        }
        assert_eq!(crop_stage(meta(&srv, c)), CROP_RIPE);
        let fruits = |srv: &Server| shared::signal::DIRS4.iter().filter(|d| srv.world.get(add(c, **d)).is_some_and(|x| x.0 == KABOCHA)).count();
        assert_eq!(fruits(&srv), 1, "une seule courge par tige");

        // Bambou : il monte bloc par bloc ; des 11 de haut il peut s'arreter, a 16 il s'arrete.
        let b0 = [c[0] - 4, c[1], c[2] - 4];
        srv.world.set(b0, BAMBOO, 0);
        for _ in 0..900 {
            for dy in 0..18 {
                srv.random_tick([b0[0], b0[1] + dy, b0[2]]);
            }
        }
        let height = (0..18).take_while(|dy| srv.world.get([b0[0], b0[1] + dy, b0[2]]).is_some_and(|x| x.0 == BAMBOO)).count() as i32;
        assert!((12..=16).contains(&height), "{height} de haut");
        assert_eq!(meta(&srv, [b0[0], b0[1] + height - 1, b0[2]]) & 8, 8, "le sommet est arrete");
        // Ses feuilles : grandes aux deux tiges du sommet, petites a la troisieme, aucune plus bas ; fines les trois
        // tiges du pied, epaisse au-dessus (BambooStalkBlock.growBamboo).
        let at = |dy: i32| meta(&srv, [b0[0], b0[1] + dy, b0[2]]);
        let top = height - 1;
        assert_eq!((bamboo_leaves(at(top)), bamboo_leaves(at(top - 1)), bamboo_leaves(at(top - 2)), bamboo_leaves(at(top - 3))), (BAMBOO_LARGE, BAMBOO_LARGE, BAMBOO_SMALL, 0));
        assert_eq!((at(0) & BAMBOO_THICK, at(2) & BAMBOO_THICK, at(3) & BAMBOO_THICK, at(top) & BAMBOO_THICK), (0, 0, 1, 1));

        // Une tige plantee en terre devient pousse ; la pousse sort sa tige (petites feuilles) et devient tige ; une
        // tige posee sur une tige epaisse est epaisse. Cassee, la pousse rend une tige ; le sabre la fend d'un coup.
        let g = [c[0] + 4, c[1] - 1, c[2] - 4];
        srv.world.set(g, GRASS, 0);
        let shoot = [g[0], g[1] + 1, g[2]];
        let _rx = player(&mut srv, [shoot[0], shoot[1], shoot[2] - 3], Some(Stack::new(BAMBOO as shared::items::Id, 8)));
        assert!(srv.place(1, g, shoot));
        assert_eq!(srv.world.get(shoot), Some((TAKENOKO, 0)));
        assert_eq!(items::drops(TAKENOKO, 0, &mut shared::util::Rng::new(3)), vec![Stack::new(BAMBOO as shared::items::Id, 1)]);
        assert_eq!(items::break_time(TAKENOKO, Some(items::tool_id(items::SWORD, 1))), Some(0.0));
        srv.temps.hasard = Some(shared::temps::COUP);
        while srv.world.get(shoot) == Some((TAKENOKO, 0)) {
            srv.random_tick(shoot);
        }
        assert_eq!((srv.world.get(shoot), srv.world.get([shoot[0], shoot[1] + 1, shoot[2]])), (Some((BAMBOO, 0)), Some((BAMBOO, bamboo_meta(false, BAMBOO_SMALL, false)))));
        let stalk = [shoot[0] + 1, shoot[1], shoot[2]];
        srv.world.set(stalk, BAMBOO, BAMBOO_THICK);
        assert!(srv.place(1, stalk, [stalk[0], stalk[1] + 1, stalk[2]]));
        assert_eq!(srv.world.get([stalk[0], stalk[1] + 1, stalk[2]]), Some((BAMBOO, BAMBOO_THICK)));

        // Theier : il se cueille au clic droit et repart du stade 1.
        let tea = [c[0] + 4, c[1], c[2] + 4];
        srv.world.set(tea, TEA, 0);
        srv.temps.hasard = Some(shared::temps::THE);
        for _ in 0..200 {
            srv.random_tick(tea);
        }
        assert_eq!(meta(&srv, tea), 3);
        let _rx = player(&mut srv, [tea[0] + 1, tea[1], tea[2]], None);
        assert!(srv.farm_use(1, tea, tea, TEA, 3));
        assert_eq!(meta(&srv, tea), 1);
        assert!(srv.drops.iter().any(|d| d.stack.id == items::TEA_LEAF));
    }

    #[test]
    fn hotaru_lichen_clings_spreads_and_falls() {
        use shared::hotaru::DOWN;
        let (mut srv, c) = lab();
        // Pose au sol (on regarde vers le bas) : la face du dessous ; il eclaire a 7.
        let _rx = player(&mut srv, [c[0] + 3, c[1], c[2]], Some(Stack::new(HOTARU as shared::items::Id, 8)));
        srv.clients.get_mut(&1).unwrap().pitch = -1.4;
        assert!(srv.place(1, [c[0], c[1] - 1, c[2]], c));
        assert_eq!(srv.world.get(c), Some((HOTARU, DOWN)));
        assert_eq!(shared::blocks::emit(HOTARU, DOWN), 7);
        // Visee avec un lichen, la case gagne une face (un mur a cote) ; couverte partout, elle ne prend plus rien.
        let wall = [c[0] + 1, c[1], c[2]];
        srv.world.set(wall, STONE, 0);
        srv.world.updates.clear();
        srv.clients.get_mut(&1).unwrap().yaw = std::f64::consts::FRAC_PI_2 as _;
        srv.clients.get_mut(&1).unwrap().pitch = 0.0;
        assert!(srv.place(1, c, c));
        assert_eq!(meta(&srv, c), DOWN | 1);
        // L'engrais l'etend d'une face.
        let before: usize = (-1..=1).flat_map(|dz| (-1..=1).map(move |dx| (dx, dz))).filter(|(dx, dz)| srv.world.get([c[0] + dx, c[1], c[2] + dz]).is_some_and(|x| x.0 == HOTARU)).count();
        assert!(srv.fertilize(c, HOTARU, DOWN | 1));
        let after: usize = (-1..=1).flat_map(|dz| (-1..=1).map(move |dx| (dx, dz))).filter(|(dx, dz)| srv.world.get([c[0] + dx, c[1], c[2] + dz]).is_some_and(|x| x.0 == HOTARU)).count();
        assert!(after == before + 1 || meta(&srv, c).count_ones() == 3, "{before} {after} {}", meta(&srv, c));
        // Le mur s'en va : sa face tombe. Le sol s'en va : le lichen disparait, sans rien laisser.
        srv.world.updates.clear();
        srv.world.set(wall, AIR, 0);
        srv.run_updates(2);
        assert_eq!(meta(&srv, c) & 1, 0);
        // Aux ciseaux, une piece par face ; a la main, rien.
        let mut rng = shared::util::Rng::new(1);
        assert_eq!(items::drops_by(HOTARU, DOWN | 1 | 16, &mut rng, shared::ench::Ench::NONE, Some(items::SHEARS))[0].n, 3);
        assert!(items::drops_by(HOTARU, DOWN, &mut rng, shared::ench::Ench::NONE, None).is_empty());
    }

    #[test]
    fn grasses_grow_tall_and_bushes_spread() {
        let (mut srv, c) = lab();
        let up = |p: [i32; 3]| [p[0], p[1] + 1, p[2]];
        // Les herbes et la fougere grandissent en deux blocs ; couvertes, l'engrais ne part pas.
        for (small, big) in [(TALLGRASS, KAYA), (WARABI, ZENMAI)] {
            srv.world.set(c, small, 0);
            srv.world.set(up(c), STONE, 0);
            srv.world.updates.clear();
            assert!(!srv.fertilize(c, small, 0));
            srv.world.set(up(c), AIR, 0);
            assert!(srv.fertilize(c, small, 0));
            assert_eq!((srv.world.get(c), srv.world.get(up(c))), (Some((big, 0)), Some((big, shared::flowers::UPPER))));
            // Le haut s'en va : le bas aussi.
            srv.world.updates.clear();
            srv.world.set(up(c), AIR, 0);
            srv.run_updates(2);
            assert_eq!(srv.world.get(c).unwrap().0, AIR, "{big}");
        }
        // L'herbe seche, sur le sable, devient haute herbe seche, qui seme de l'herbe seche a cote.
        let sand = [c[0] + 3, c[1] - 1, c[2]];
        for dx in -1..=1 {
            for dz in -1..=1 {
                srv.world.set([sand[0] + dx, sand[1], sand[2] + dz], SAND, 0);
            }
        }
        let p = up(sand);
        srv.world.set(p, KARESHIBA, 0);
        srv.world.updates.clear();
        assert!(srv.fertilize(p, KARESHIBA, 0));
        assert_eq!(srv.world.get(p).unwrap().0, KARE_SUSUKI);
        assert!(srv.fertilize(p, KARE_SUSUKI, 0));
        let n = shared::signal::DIRS4.iter().filter(|d| srv.world.get([p[0] + d[0], p[1], p[2] + d[2]]).is_some_and(|x| x.0 == KARESHIBA)).count();
        assert_eq!(n, 1);
        // Le sasa essaime sur la terre, jusqu'a ce qu'il n'ait plus de place.
        let q = [c[0] - 3, c[1], c[2] - 3];
        srv.world.set(q, SASA, 0);
        srv.world.updates.clear();
        let grown = (0..6).filter(|_| srv.fertilize(q, SASA, 0)).count();
        assert_eq!(grown, 4);
        // Les ciseaux : deux herbes des hautes herbes ; le buisson mort donne de 0 a 2 batons a la main.
        let mut rng = shared::util::Rng::new(3);
        let shears = Some(items::SHEARS);
        assert_eq!(items::drops_by(KAYA, 0, &mut rng, shared::ench::Ench::NONE, shears), vec![Stack::new(TALLGRASS, 2)]);
        assert!(items::drops_by(KAYA, shared::flowers::UPPER, &mut rng, shared::ench::Ench::NONE, shears).is_empty());
        let sticks: Vec<u8> = (0..300).map(|_| items::drops(KAREKI, 0, &mut rng).first().map_or(0, |s| s.n)).collect();
        assert!(sticks.iter().all(|n| *n <= 2) && sticks.contains(&0) && sticks.contains(&2));
        assert!(items::drops(SASA, 0, &mut rng).is_empty() && items::drops_by(SASA, 0, &mut rng, shared::ench::Ench::NONE, shears) == vec![Stack::new(SASA, 1)]);
        assert_eq!(items::drops(HOTARUBUKURO, 0, &mut rng), vec![Stack::new(HOTARUBUKURO, 1)]);
        assert_eq!(shared::blocks::emit(HOTARUBUKURO, 0), 2);
    }

    #[test]
    fn bone_meal_spreads_moss() {
        let (mut srv, c) = lab();
        let floor = [c[0], c[1] - 1, c[2]];
        srv.world.set(floor, MOSS, 0);
        srv.world.set(c, STONE, 0);
        srv.world.updates.clear();
        // Couverte, la mousse ne prend pas l'engrais.
        assert!(!srv.fertilize(floor, MOSS, 0));
        srv.world.set(c, AIR, 0);
        srv.world.updates.clear();
        assert!(srv.fertilize(floor, MOSS, 0));
        let at = |srv: &Server, dx: i32, dy: i32, dz: i32| srv.world.get([c[0] + dx, c[1] + dy, c[2] + dz]).map_or(AIR, |x| x.0);
        // Le carre de 3 x 3 du milieu est toujours couvert ; jamais au-dela de trois cases, ni les coins.
        assert!((-1..=1).all(|dx| (-1..=1).all(|dz| at(&srv, dx, -1, dz) == MOSS)));
        let mossy: Vec<(i32, i32)> = (-6..=6).flat_map(|dz| (-6..=6).map(move |dx| (dx, dz))).filter(|(dx, dz)| at(&srv, *dx, -1, *dz) == MOSS).collect();
        assert!(mossy.iter().all(|(dx, dz)| dx.abs() <= 3 && dz.abs() <= 3 && !(dx.abs() == 3 && dz.abs() == 3)), "{mossy:?}");
        // Dessus, des tapis et des herbes, sur une partie seulement.
        let mut plants = 0;
        for _ in 0..20 {
            srv.fertilize(floor, MOSS, 0);
            for &(dx, dz) in &mossy {
                plants += matches!(at(&srv, dx, 0, dz), MOSS_CARPET | TALLGRASS) as usize;
            }
            for dz in -6..=6 {
                for dx in -6..=6 {
                    if (dx, dz) != (0, 0) {
                        srv.world.set([c[0] + dx, c[1], c[2] + dz], AIR, 0);
                    }
                }
            }
        }
        assert!(plants > 20, "{plants}");
        // Le tapis tient sur tout ce qui n'est pas de l'air.
        assert!(items::support_ok(MOSS_CARPET, STONE) && !items::support_ok(MOSS_CARPET, AIR));
    }

    #[test]
    fn mushrooms_grow_huge_with_bone_meal() {
        let (mut srv, c) = lab();
        let up = |k: i32| [c[0], c[1] + k, c[2]];
        // Sur la pierre, rien ne pousse ; la poudre part quand meme.
        srv.world.set(up(-1), STONE, 0);
        srv.world.set(c, SHIITAKE, 0);
        srv.world.updates.clear();
        assert!((0..20).all(|_| srv.fertilize(c, SHIITAKE, 0) && srv.world.get(c).unwrap().0 == SHIITAKE));
        // Sur la terre, quatre fois sur dix.
        srv.world.set(up(-1), DIRT, 0);
        srv.world.updates.clear();
        let tries = (1..=40).find(|_| {
            assert!(srv.fertilize(c, SHIITAKE, 0));
            srv.world.get(c).unwrap().0 != SHIITAKE
        });
        assert!(tries.is_some_and(|n| n < 40));
        srv.run_updates(2);
        let h = (0..).take_while(|k| srv.world.get(up(*k)).is_some_and(|x| x.0 == KINOKO_E)).count() as i32;
        assert!(matches!(h, 4..=6 | 8 | 10 | 12), "{h}");
        let cap = up(h);
        assert_eq!(srv.world.get(cap).unwrap().0, ONI_SHIITAKE);
        let layer = (-3..=3).flat_map(|dz| (-3..=3).map(move |dx| (dx, dz))).filter(|(dx, dz)| srv.world.get([cap[0] + dx, cap[1], cap[2] + dz]).is_some_and(|x| x.0 == ONI_SHIITAKE)).count();
        assert_eq!(layer, 45);
        // Au milieu du chapeau, la chair partout sauf dessus ; au bord ouest, la peau a l'ouest.
        assert_eq!(meta(&srv, cap), 1 | 2 | 8 | 16 | 32);
        assert_eq!(meta(&srv, [cap[0] - 3, cap[1], cap[2]]) & 2, 0);
        // Un bloc pose a la main montre sa chair face a son pareil, et son pareil aussi.
        let q = [c[0] - 4, c[1], c[2] + 4];
        srv.world.set(q, ONI_BENITENGU, 0);
        srv.world.updates.clear();
        let _rx = player(&mut srv, [c[0] + 4, c[1], c[2] - 4], Some(Stack::new(ONI_BENITENGU as shared::items::Id, 4)));
        let r = [q[0] + 1, q[1], q[2]];
        assert!(srv.place(1, q, r));
        srv.run_updates(2);
        assert_eq!((meta(&srv, r), meta(&srv, q)), (2, 1));
    }

    /// D6f : le satsuki devient un arbre a la poudre d'os, sur sa terre nebari ; la terre nebari fait pendre des
    /// racines higene.
    #[test]
    fn satsuki_grows_into_a_tree_and_roots_hang() {
        let (mut srv, c) = lab();
        let up = |k: i32| [c[0], c[1] + k, c[2]];
        srv.world.set(up(-1), GRASS, 0);
        srv.world.set(c, SATSUKI_HANA, 0);
        srv.world.updates.clear();
        // Sous l'eau, rien.
        srv.world.set(up(1), WATER, 0);
        assert!(!srv.fertilize(c, SATSUKI_HANA, 0));
        srv.world.set(up(1), AIR, 0);
        let tries = (1..=40).find(|_| {
            assert!(srv.fertilize(c, SATSUKI_HANA, 0));
            srv.world.get(c).unwrap().0 != SATSUKI_HANA
        });
        assert!(tries.is_some_and(|n| n < 40));
        assert_eq!((srv.world.get(up(-1)).unwrap().0, srv.world.get(c).unwrap().0), (NE_TSUCHI, LOG));
        let around = (-6..=6).flat_map(|dx| (-6..=6).flat_map(move |dz| (0..10).map(move |dy| [dx, dy, dz])));
        let (mut plain, mut blooming) = (0, 0);
        for d in around {
            match srv.world.get([c[0] + d[0], c[1] + d[1], c[2] + d[2]]).map(|x| x.0) {
                Some(shared::woods::SATSUKI_LEAVES) => plain += 1,
                Some(shared::woods::SATSUKI_HANA_LEAVES) => blooming += 1,
                _ => {}
            }
        }
        assert!(plain > blooming && blooming > 0 && plain + blooming > 20, "{plain} {blooming}");
        // La terre nebari au plafond : des racines dessous, si l'air est libre.
        let roof = [c[0] - 7, c[1] + 4, c[2]];
        srv.world.set(roof, NE_TSUCHI, 0);
        let below = [roof[0], roof[1] - 1, roof[2]];
        srv.world.set(below, AIR, 0);
        srv.world.updates.clear();
        assert!(srv.fertilize(roof, NE_TSUCHI, 0));
        assert_eq!(srv.world.get(below).unwrap().0, HIGENE);
        assert!(!srv.fertilize(roof, NE_TSUCHI, 0));
        // Sans sa terre au-dessus, la racine tombe.
        srv.world.set(roof, AIR, 0);
        srv.run_updates(2);
        assert_eq!(srv.world.get(below).unwrap().0, AIR);
    }

    /// D6f : la litiere ochiba s'empile jusqu'a quatre feuilles sur un dessus plein, rend une piece par feuille, ne
    /// prend pas d'engrais, et un feuillage seche au four en donne une.
    #[test]
    fn ochiba_piles_up_to_four_leaves() {
        use shared::flowers::petal_count;
        let (mut srv, c) = lab();
        let floor = [c[0], c[1] - 1, c[2]];
        let up = [c[0], c[1] + 1, c[2]];
        let _rx = player(&mut srv, [c[0], c[1], c[2] + 3], Some(Stack::new(OCHIBA, 8)));
        srv.use_item(1, Some((floor, c)));
        for n in 2..=4 {
            srv.use_item(1, Some((c, up)));
            assert_eq!(srv.world.get(c).map(|x| (x.0, petal_count(x.1))), Some((OCHIBA, n)));
        }
        // Une cinquieme va au-dessus, ou rien ne la porte.
        srv.use_item(1, Some((c, up)));
        assert_eq!(srv.world.get(up).map(|x| x.0), Some(AIR));
        assert!(!srv.fertilize(c, OCHIBA, meta(&srv, c)));
        assert_eq!(items::drops(OCHIBA, meta(&srv, c), &mut shared::util::Rng::new(1))[0], Stack::new(OCHIBA, 4));
        // Pas sur une moitie basse de demi-bloc ; elle tombe quand son sol s'en va.
        assert!(!items::support_ok(OCHIBA, AIR) && items::support_ok(OCHIBA, STONE));
        srv.break_block(floor, true);
        srv.run_updates(3);
        assert_eq!(srv.world.get(c).map(|x| x.0), Some(AIR));
        let leaves = shared::woods::leaves(shared::woods::KAEDE);
        assert_eq!((shared::craft::smelt(leaves), items::compost_chance(OCHIBA as shared::items::Id)), (Some(OCHIBA as shared::items::Id), 0.3));
        assert!(shared::craft::fuel(OCHIBA as shared::items::Id) > 0.0);
        assert!(items::replaceable(OCHIBA));
    }

    /// D6f : le tapis de haigoke monte contre les murs, se coiffe d'un tapis du haut a l'engrais et le perd avec son
    /// mur ; la pendante s'allonge et tombe sans plafond ; le bloc s'etend en tache.
    #[test]
    fn haigoke_carpets_climb_and_hangers_grow() {
        use shared::haigoke::{side, with_side, LOW, NONE, TALL};
        let (mut srv, c) = lab();
        let floor = [c[0], c[1] - 1, c[2]];
        let up = [c[0], c[1] + 1, c[2]];
        let (wall, wall_up) = ([c[0] + 1, c[1], c[2]], [c[0] + 1, c[1] + 1, c[2]]);
        srv.world.set(wall, STONE, 0);
        srv.world.set(wall_up, STONE, 0);
        let _rx = player(&mut srv, [c[0] - 3, c[1], c[2]], Some(Stack::new(HAIGOKE_SHIKI, 8)));
        assert!(srv.place(1, floor, c));
        let m = meta(&srv, c);
        assert!(side(m, 0) != NONE && (1..4).all(|k| side(m, k) == NONE), "{m}");
        // Sans tapis du haut, l'engrais en pose un contre le mur ; le bas devient haut.
        srv.world.set(up, AIR, 0);
        srv.world.set(c, HAIGOKE_SHIKI, with_side(0, 0, LOW));
        assert!(srv.fertilize(c, HAIGOKE_SHIKI, meta(&srv, c)));
        assert_eq!(srv.world.get(up), Some((HAIGOKE_SHIKI_UE, with_side(0, 0, LOW))));
        assert_eq!(meta(&srv, c), with_side(0, 0, TALL));
        assert!(!srv.fertilize(c, HAIGOKE_SHIKI, meta(&srv, c)));
        // Le mur du haut s'en va : le tapis du haut disparait, le bas redevient bas.
        srv.world.set(wall_up, AIR, 0);
        srv.run_updates(4);
        assert_eq!(srv.world.get(up).map(|x| x.0), Some(AIR));
        assert_eq!(meta(&srv, c), with_side(0, 0, LOW));
        assert!(items::drops(HAIGOKE_SHIKI_UE, 0, &mut shared::util::Rng::new(1)).is_empty());
        // La pendante : l'engrais l'allonge, son bout descend ; sans plafond, tout tombe.
        let roof = [c[0] - 3, c[1] + 6, c[2]];
        srv.world.set(roof, STONE, 0);
        let hang = [roof[0], roof[1] - 1, roof[2]];
        srv.world.set(hang, HAIGOKE_TARE, 1);
        assert!(srv.fertilize(hang, HAIGOKE_TARE, 1));
        let low = [hang[0], hang[1] - 1, hang[2]];
        assert_eq!((srv.world.get(hang), srv.world.get(low)), (Some((HAIGOKE_TARE, 0)), Some((HAIGOKE_TARE, 1))));
        srv.world.set(roof, AIR, 0);
        srv.run_updates(6);
        assert_eq!((srv.world.get(hang).map(|x| x.0), srv.world.get(low).map(|x| x.0)), (Some(AIR), Some(AIR)));
        let mut rng = shared::util::Rng::new(1);
        assert!(items::drops_by(HAIGOKE_TARE, 0, &mut rng, shared::ench::Ench::NONE, None).is_empty());
        assert_eq!(items::drops_by(HAIGOKE_TARE, 0, &mut rng, shared::ench::Ench::NONE, Some(items::SHEARS)), vec![Stack::new(HAIGOKE_TARE, 1)]);
        // Le bloc s'etend sur la terre autour de lui.
        let block = [c[0] - 2, c[1] - 1, c[2] - 3];
        srv.world.set(block, HAIGOKE, 0);
        assert!(srv.fertilize(block, HAIGOKE, 0));
        let spread = (-4..=4).flat_map(|dx| (-4..=4).map(move |dz| (dx, dz))).filter(|(dx, dz)| srv.world.get([block[0] + dx, block[1], block[2] + dz]).is_some_and(|x| x.0 == HAIGOKE)).count();
        assert!(spread > 6, "{spread}");
        assert_eq!((items::compost_chance(HAIGOKE as shared::items::Id), items::compost_chance(HAIGOKE_SHIKI as shared::items::Id)), (0.65, 0.3));
        // Son tapis tombe quand son sol s'en va.
        srv.break_block(floor, true);
        srv.run_updates(3);
        assert_eq!(srv.world.get(c).map(|x| x.0), Some(AIR));
    }

    /// D6f : le coeur de kodama dort entre deux buches de yanagi le jour, s'eveille la nuit, se deracine sans elles ;
    /// il rend de l'urushi ; l'amas d'urushi se colle aux faces pleines et donne une piece par face.
    #[test]
    fn other_soils_till_spread_and_feed_mushrooms() {
        let (mut srv, c) = lab();
        srv.temps.hasard = Some(shared::temps::HERBE);
        let ground = [c[0], c[1] - 1, c[2]];
        // La houe rend la terre aretsuchi a la terre ; la fiole d'eau en fait de la boue.
        srv.world.set(ground, ARETSUCHI, 0);
        let _rx = player(&mut srv, [c[0] + 2, c[1], c[2]], Some(Stack::new(items::tool_id(items::HOE, 0), 1)));
        assert!(srv.use_tool(1, ground, c));
        assert_eq!(srv.world.get(ground).map(|x| x.0), Some(DIRT));
        assert!(shared::hirugi::to_mud(ARETSUCHI));
        // Le kinshi gagne la terre voisine a la lumiere.
        srv.world.set(ground, KINSHI, 0);
        srv.time = 0.25;
        for _ in 0..60 {
            srv.tick_grass(ground, KINSHI);
        }
        let near = (-1..=1).flat_map(|dx| (-1..=1).map(move |dz| [8 + dx, 300, 8 + dz])).filter(|q| srv.world.get(*q).is_some_and(|x| x.0 == KINSHI)).count();
        assert!(near > 3, "{near}");
        // Les champignons tiennent sur l'humus et le kinshi a toute lumiere.
        srv.world.set(ground, FUYODO, 0);
        assert!(srv.mushroom_ok(c));
        srv.world.set(ground, STONE, 0);
        assert!(!srv.mushroom_ok(c));
        // Sans le Toucher de soie, l'humus et le kinshi rendent de la terre.
        let mut rng = shared::util::Rng::new(2);
        assert_eq!(items::drops(FUYODO, 0, &mut rng), vec![Stack::new(DIRT, 1)]);
        assert_eq!(items::drops(KINSHI, 0, &mut rng), vec![Stack::new(DIRT, 1)]);
        let silk = shared::ench::Ench::NONE.with(shared::ench::SILK_TOUCH, 1);
        assert_eq!(items::drops_with(FUYODO, 0, &mut rng, silk), vec![Stack::new(FUYODO, 1)]);
        assert_eq!(items::drops(ARETSUCHI, 0, &mut rng), vec![Stack::new(ARETSUCHI, 1)]);
        assert!(shared::blocks::is_dirt(FUYODO) && items::support_ok(shared::woods::sapling(shared::woods::SUGI), ARETSUCHI));
    }

    #[test]
    fn mangroves_root_in_the_mud_and_hang_their_propagules() {
        let (mut srv, c) = lab();
        let ground = [c[0], c[1] - 1, c[2]];
        // Une fiole d'eau versee sur la terre : de la boue, et le tokkuri vide.
        let _rx = player(&mut srv, [c[0] + 2, c[1], c[2]], Some(shared::potion::stack(items::POTION, shared::potion::WATER)));
        assert!(!srv.use_tool(1, ground, [c[0], c[1] - 2, c[2]]));
        assert!(srv.use_tool(1, ground, c));
        assert_eq!((srv.world.get(ground).map(|x| x.0), srv.clients[&1].inv[0].map(|s| s.id)), (Some(DORO), Some(items::TOKKURI)));
        // On s'y enfonce de deux seiziemes, mais elle porte ce qu'on y pose ; une pousse y prend racine.
        assert_eq!(shared::blocks::boxes(DORO, 0, true, |_, _| AIR), vec![[0.0, 0.0, 0.0, 1.0, 0.875, 1.0]]);
        assert!(shared::blocks::sturdy_up(DORO, 0) && items::support_ok(shared::woods::sapling(shared::woods::HIRUGI), DORO));
        assert!(!shared::blocks::opaque(HIRUGI_NE) && shared::blocks::opaque(DORO_NE));
        // Un sol de boue sur la pierre, assez large pour les racines : un hirugi y pousse sur ses racines.
        for dz in -10..=10 {
            for dx in -10..=10 {
                srv.world.set([8 + dx, 299, 8 + dz], STONE, 0);
                srv.world.set([8 + dx, 300, 8 + dz], DORO, 0);
                for dy in 1..=30 {
                    srv.world.set([8 + dx, 300 + dy, 8 + dz], AIR, 0);
                }
            }
        }
        let sapling = shared::woods::sapling(shared::woods::HIRUGI);
        let grown = (0..40).any(|_| {
            srv.world.set(c, sapling, 0);
            srv.grow_tree(c)
        });
        assert!(grown, "le hirugi ne pousse pas");
        let (mut roots, mut muddy) = (0, 0);
        for dz in -10..=10 {
            for dx in -10..=10 {
                for y in 299..=310 {
                    match srv.world.get([8 + dx, y, 8 + dz]).map(|x| x.0) {
                        Some(HIRUGI_NE) => roots += 1,
                        Some(DORO_NE) => muddy += 1,
                        _ => {}
                    }
                }
            }
        }
        assert!(roots >= 5 && muddy >= 1, "{roots} {muddy}");
        // La poudre d'os sous un feuillage de hirugi fait pendre une pousse, qu'elle fait murir.
        let leaf = [c[0] + 6, c[1] + 40, c[2] + 6];
        let hang = [leaf[0], leaf[1] - 1, leaf[2]];
        srv.world.set(leaf, shared::hirugi::leaves(), shared::woods::LEAF_WILD);
        assert!(srv.fertilize(leaf, shared::hirugi::leaves(), shared::woods::LEAF_WILD));
        assert_eq!(srv.world.get(hang), Some((HIRUGI_TSURI, 0)));
        assert!(!srv.fertilize(leaf, shared::hirugi::leaves(), shared::woods::LEAF_WILD));
        let mut rng = shared::util::Rng::new(3);
        assert!(items::drops(HIRUGI_TSURI, 0, &mut rng).is_empty());
        assert!(srv.fertilize(hang, HIRUGI_TSURI, 0));
        srv.temps.hasard = Some(shared::temps::HIRUGI);
        for _ in 0..20 {
            srv.random_tick(hang);
        }
        assert_eq!(meta(&srv, hang), shared::hirugi::RIPE);
        assert!(!srv.fertilize(hang, HIRUGI_TSURI, shared::hirugi::RIPE));
        assert_eq!(items::drops(HIRUGI_TSURI, shared::hirugi::RIPE, &mut rng), vec![Stack::new(sapling, 1)]);
        assert_eq!(items::place_block(HIRUGI_TSURI as items::Id), None);
        // Sans son feuillage, elle tombe.
        srv.world.set(leaf, AIR, 0);
        srv.run_updates(3);
        assert_eq!(srv.world.get(hang).map(|x| x.0), Some(AIR));
        // Les recettes : la boue tassee, les racines boueuses ; les racines brulent comme le bois.
        let made = |want: &[items::Id]| {
            let mut want = want.to_vec();
            want.sort();
            shared::craft::recipes().iter().find(|r| r.shapeless && { let mut a = r.cells.clone(); a.sort(); a == want }).map(|r| (r.out, r.n))
        };
        assert_eq!(made(&[DORO as items::Id, items::WHEAT_ITEM]), Some((DORO_KATAME as items::Id, 1)));
        assert_eq!(made(&[DORO as items::Id, HIRUGI_NE as items::Id]), Some((DORO_NE as items::Id, 1)));
        assert!(shared::craft::fuel(HIRUGI_NE as items::Id) > 0.0 && items::compost_chance(HIRUGI_NE as items::Id) == 0.3);
    }

    #[test]
    fn kodama_wakes_at_night_and_gives_resin() {
        use shared::kodama::{state, AWAKE, DORMANT, UPROOTED};
        let (mut srv, c) = lab();
        let log = shared::woods::log(shared::woods::YANAGI);
        let (below, heart, above) = ([c[0], c[1], c[2]], [c[0], c[1] + 1, c[2]], [c[0], c[1] + 2, c[2]]);
        srv.world.set(below, log, 0);
        srv.world.set(above, log, 0);
        srv.time = 0.25;
        let _rx = player(&mut srv, [c[0] + 3, c[1], c[2]], Some(Stack::new(KODAMA, 2)));
        // Pose contre le cote du tronc : couche dans l'axe x, donc deracine.
        assert!(srv.place(1, below, [c[0] + 1, c[1], c[2]]));
        assert_eq!(state(meta(&srv, [c[0] + 1, c[1], c[2]])), UPROOTED);
        srv.world.set([c[0] + 1, c[1], c[2]], AIR, 0);
        // Debout entre les deux buches : il dort a midi.
        srv.world.set(heart, KODAMA, 0);
        srv.kodama_state(heart, 0);
        assert_eq!(state(meta(&srv, heart)), DORMANT);
        // La nuit tombe : au plus une seconde plus tard, il s'eveille.
        srv.time = 0.75;
        srv.run_updates(25);
        assert_eq!(state(meta(&srv, heart)), AWAKE);
        // Sans la buche du dessus, il se deracine.
        srv.world.set(above, AIR, 0);
        srv.run_updates(3);
        assert_eq!(state(meta(&srv, heart)), UPROOTED);
        let mut rng = shared::util::Rng::new(4);
        let d = items::drops(KODAMA, 0, &mut rng);
        assert!(d.len() == 1 && d[0].id == URUSHI_KAI as items::Id && (1..=3).contains(&d[0].n));
        let silk = shared::ench::Ench::NONE.with(shared::ench::SILK_TOUCH, 1);
        assert_eq!(items::drops_with(KODAMA, 0, &mut rng, silk), vec![Stack::new(KODAMA, 1)]);
        assert_eq!((items::block_xp(KODAMA, shared::kodama::NATURAL, &mut rng) >= 20, items::block_xp(KODAMA, 0, &mut rng)), (true, 0));
        // L'amas d'urushi : au sol, puis contre la buche ; une piece par face.
        let spot = [c[0] - 1, c[1], c[2]];
        if let Some(cl) = srv.clients.get_mut(&1) {
            cl.inv[cl.sel] = Some(Stack::new(URUSHI_KAI, 4));
        }
        assert!(srv.place(1, [spot[0], spot[1] - 1, spot[2]], spot));
        assert_eq!(srv.world.get(spot).map(|x| (x.0, shared::hotaru::count(x.1))), Some((URUSHI_KAI, 1)));
        srv.world.set(spot, URUSHI_KAI, shared::hotaru::DOWN | shared::hotaru::bit([1, 0, 0]));
        assert_eq!(items::drops(URUSHI_KAI, meta(&srv, spot), &mut rng), vec![Stack::new(URUSHI_KAI, 2)]);
        // Le tronc s'en va : la face qui y tenait tombe.
        srv.world.set(below, AIR, 0);
        srv.run_updates(3);
        assert_eq!(meta(&srv, spot), shared::hotaru::DOWN);
        assert_eq!(shared::craft::smelt(URUSHI_KAI as items::Id), Some(items::URUSHI_RENGA));
    }

    /// D6f : la feve se pose contre un kusu, la cabosse murit au hasard ou a l'engrais, rend une ou trois feves, et
    /// tombe sans son tronc.
    #[test]
    fn kakao_hangs_on_kusu_and_ripens() {
        let (mut srv, c) = lab();
        srv.temps.hasard = Some(shared::temps::CABOSSE / 5.0);
        let log = [c[0], c[1], c[2]];
        srv.world.set(log, shared::woods::log(shared::woods::KUSU), 0);
        let side = [c[0] + 1, c[1], c[2]];
        let _rx = player(&mut srv, [c[0] + 3, c[1] - 1, c[2]], Some(Stack::new(items::KAKAO_MAME, 4)));
        // Pas sur le dessus, ni contre un hinoki.
        assert!(!srv.place(1, log, [c[0], c[1] + 1, c[2]]));
        assert!(srv.place(1, log, side));
        assert_eq!(srv.world.get(side), Some((KAKAO, shared::kakao::meta(1, 0))));
        srv.world.set([c[0] - 3, c[1], c[2]], shared::woods::log(shared::woods::HINOKI), 0);
        assert!(!srv.place(1, [c[0] - 3, c[1], c[2]], [c[0] - 2, c[1], c[2]]));
        // L'engrais : un age de plus, jusqu'au troisieme.
        assert!(srv.fertilize(side, KAKAO, meta(&srv, side)));
        assert!(srv.fertilize(side, KAKAO, meta(&srv, side)));
        assert_eq!(shared::kakao::age(meta(&srv, side)), 2);
        assert!(!srv.fertilize(side, KAKAO, meta(&srv, side)));
        // Mure, elle rend trois feves ; verte, une.
        assert_eq!(items::drops(KAKAO, meta(&srv, side), &mut shared::util::Rng::new(1))[0], Stack::new(items::KAKAO_MAME, 3));
        assert_eq!(items::drops(KAKAO, shared::kakao::meta(1, 1), &mut shared::util::Rng::new(1))[0], Stack::new(items::KAKAO_MAME, 1));
        // Au hasard, une fois sur cinq par tic.
        let back = [c[0], c[1], c[2] + 1];
        srv.world.set(back, KAKAO, shared::kakao::meta(3, 0));
        let mut ticks = 0;
        while shared::kakao::age(meta(&srv, back)) == 0 {
            srv.random_tick(back);
            ticks += 1;
        }
        assert!(ticks < 80, "{ticks}");
        // Le tronc s'en va : les cabosses tombent.
        srv.drops.clear();
        srv.break_block(log, true);
        srv.run_updates(3);
        assert!(srv.world.get(side).is_some_and(|x| x.0 == AIR) && srv.world.get(back).is_some_and(|x| x.0 == AIR));
        assert!(srv.drops.iter().any(|d| d.stack == Stack::new(items::KAKAO_MAME, 3)));
        assert_eq!((items::compost_chance(items::KAKAO_MAME), items::meal(items::KUKKI)), (0.65, Some((2.0, 0.4))));
    }

    /// D6g : le saru-no-koshikake se colle a tout flanc plein, grandit a l'engrais, rend un ou deux de lui-meme, et
    /// tombe sans son appui.
    #[test]
    fn saru_clings_to_sides_and_grows_big() {
        let (mut srv, c) = lab();
        let wall = [c[0], c[1], c[2]];
        srv.world.set(wall, STONE, 0);
        let side = [c[0] + 1, c[1], c[2]];
        let _rx = player(&mut srv, [c[0] + 3, c[1] - 1, c[2]], Some(Stack::new(SARU as items::Id, 4)));
        // Pas sur le dessus ; contre le flanc, tourne vers lui.
        assert!(!srv.place(1, wall, [c[0], c[1] + 1, c[2]]));
        assert!(srv.place(1, wall, side));
        assert_eq!(srv.world.get(side), Some((SARU, shared::saru::meta(1, false))));
        // L'engrais le fait grand, une fois.
        assert!(srv.fertilize(side, SARU, meta(&srv, side)));
        assert!(shared::saru::big(meta(&srv, side)));
        assert!(!srv.fertilize(side, SARU, meta(&srv, side)));
        assert_eq!(items::drops(SARU, meta(&srv, side), &mut shared::util::Rng::new(1)), vec![Stack::new(SARU as items::Id, 2)]);
        assert_eq!(items::drops(SARU, shared::saru::meta(1, false), &mut shared::util::Rng::new(1)), vec![Stack::new(SARU as items::Id, 1)]);
        // Il ne pousse pas seul.
        let before = meta(&srv, side);
        let small = [c[0], c[1], c[2] + 1];
        srv.world.set(small, SARU, shared::saru::meta(3, false));
        for _ in 0..200 {
            srv.random_tick(small);
        }
        assert_eq!(meta(&srv, small), shared::saru::meta(3, false));
        // Le mur s'en va : il tombe.
        srv.drops.clear();
        srv.break_block(wall, true);
        srv.run_updates(3);
        assert!(srv.world.get(side).is_some_and(|x| x.0 == AIR) && srv.world.get(small).is_some_and(|x| x.0 == AIR));
        assert!(srv.drops.iter().any(|d| d.stack == Stack::new(SARU as items::Id, 2)) && before != 0);
        assert_eq!(items::compost_chance(SARU as items::Id), 0.65);
    }

    /// D6f : le fuki devient akita-buki ; la feuille penche sous les pas, bascule, se redresse ; le ki la tient ;
    /// une fleche la fait basculer ; l'engrais l'allonge ; casser la tige abat la plante.
    #[test]
    fn fuki_grows_and_akitabuki_tilts() {
        use shared::fuki::{tilt, FULL, NONE, PARTIAL, UNSTABLE};
        let (mut srv, c) = lab();
        let up = |k: i32| [c[0], c[1] + k, c[2]];
        srv.world.set(up(-1), NENDO, 0);
        srv.world.set(c, FUKI, 2);
        srv.world.set(up(1), FUKI, 2 | DOOR_UPPER);
        srv.world.updates.clear();
        srv.run_updates(2);
        assert_eq!(srv.world.get(up(1)).unwrap().0, FUKI);
        assert!(srv.fertilize(up(1), FUKI, 2 | DOOR_UPPER));
        srv.run_updates(2);
        let h = (0..8).take_while(|k| srv.world.get(up(*k)).is_some_and(|x| shared::fuki::is_big(x.0))).count() as i32;
        assert!((2..=5).contains(&h), "{h}");
        let head = up(h - 1);
        assert_eq!(srv.world.get(head).unwrap(), (AKITABUKI, 2));
        assert!((0..h - 1).all(|k| srv.world.get(up(k)).unwrap() == (AKITABUKI_E, 2)));
        assert_eq!(srv.world.get(up(h)).unwrap().0, AIR);
        // L'engrais l'allonge d'un bloc, par sa tige comme par sa feuille.
        assert!(srv.fertilize(c, AKITABUKI_E, 2));
        srv.run_updates(2);
        let head = up(h);
        assert_eq!((srv.world.get(up(h - 1)).unwrap().0, srv.world.get(head).unwrap().0), (AKITABUKI_E, AKITABUKI));
        // Quelqu'un se pose sur la feuille : 10 ticks, elle penche ; 10 de plus, elle bascule ; 100, elle se redresse.
        let _rx = player(&mut srv, head, None);
        srv.clients.get_mut(&1).unwrap().pos[1] = head[1] as f64 + 15.0 / 16.0;
        srv.tick_signal();
        assert_eq!(tilt(meta(&srv, head)), UNSTABLE);
        srv.clients.remove(&1);
        srv.run_updates(10);
        assert_eq!(tilt(meta(&srv, head)), PARTIAL);
        srv.run_updates(10);
        assert_eq!(tilt(meta(&srv, head)), FULL);
        assert_eq!(blocks::boxes(AKITABUKI, meta(&srv, head), true, |_, _| AIR).len(), 1);
        srv.run_updates(99);
        assert_eq!(tilt(meta(&srv, head)), FULL);
        srv.run_updates(1);
        assert_eq!(tilt(meta(&srv, head)), NONE);
        // Une fleche : basculee d'un coup.
        srv.hit_target(head, Vec3::new(head[0] as f64 + 0.5, head[1] as f64 + 0.9, head[2] as f64 + 0.5));
        assert_eq!(tilt(meta(&srv, head)), FULL);
        // Une poussee la redresse et la tient droite.
        let lever = [head[0] + 1, head[1], head[2]];
        srv.world.set([lever[0], lever[1] - 1, lever[2]], STONE, 0);
        srv.world.set(lever, LEVER, 1);
        srv.run_updates(2);
        assert_eq!(tilt(meta(&srv, head)), NONE);
        let _rx = player(&mut srv, head, None);
        srv.clients.get_mut(&1).unwrap().pos[1] = head[1] as f64 + 15.0 / 16.0;
        srv.tick_signal();
        assert_eq!(tilt(meta(&srv, head)), NONE);
        srv.clients.remove(&1);
        // Casser la tige du bas abat toute la plante, et chaque piece rend un akita-buki.
        srv.drops.clear();
        srv.break_block(c, true);
        srv.run_updates(4);
        assert!((0..=h).all(|k| srv.world.get(up(k)).unwrap().0 == AIR));
        assert_eq!(srv.drops.iter().filter(|d| d.stack.id == AKITABUKI as shared::items::Id).map(|d| d.stack.n as i32).sum::<i32>(), h + 1);
        // Pose sur un akita-buki, un akita-buki fait de l'autre une tige.
        srv.world.set(c, AKITABUKI, 1);
        srv.world.set(up(1), AKITABUKI, 1);
        srv.run_updates(2);
        assert_eq!((srv.world.get(c).unwrap(), srv.world.get(up(1)).unwrap()), ((AKITABUKI_E, 1), (AKITABUKI, 1)));
    }

    #[test]
    fn hozuki_hangs_grows_ripens_and_falls() {
        let (mut srv, c) = lab();
        srv.temps.hasard = Some(shared::temps::HOZUKI / 4.0);
        // Un plafond de pierre a sept de haut ; on y plante un fruit de hozuki (pose sous la pierre).
        let roof = [c[0], c[1] + 7, c[2]];
        srv.world.set(roof, STONE, 0);
        let spot = [roof[0], roof[1] - 1, roof[2]];
        let _rx = player(&mut srv, [c[0] + 1, c[1], c[2]], Some(Stack::new(items::HOZUKI_MI, 4)));
        assert!(srv.place(1, roof, spot));
        let (b, m) = srv.world.get(spot).unwrap();
        assert!(b == HOZUKI && m & 31 < HOZUKI_AGE_MAX && m & HOZUKI_LIT == 0);
        // Pas de hozuki sur le sol.
        assert!(!srv.place(1, [c[0] + 2, c[1] - 1, c[2]], [c[0] + 2, c[1], c[2]]));
        // Le bout pousse vers le bas ; ce qui est au-dessus devient liane, et seul le bas reste un bout.
        srv.world.set(spot, HOZUKI, 0);
        srv.world.updates.clear();
        for _ in 0..400 {
            let mut q = spot;
            while srv.world.get(q).is_some_and(|x| x.0 == HOZUKI_PLANT) {
                q[1] -= 1;
            }
            if srv.world.get(q).is_some_and(|x| x.0 == HOZUKI) {
                srv.random_tick(q);
            }
            srv.run_updates(1);
        }
        let column: Vec<B> = (0..7).map(|k| srv.world.get([spot[0], spot[1] - k, spot[2]]).map_or(AIR, |x| x.0)).collect();
        assert_eq!(column.iter().filter(|b| **b == HOZUKI).count(), 1, "{column:?}");
        let tip = column.iter().position(|b| *b == HOZUKI).unwrap();
        assert!(tip >= 3 && column[..tip].iter().all(|b| *b == HOZUKI_PLANT) && column[tip + 1..].iter().all(|b| *b == AIR), "{column:?}");
        // L'age monte d'un cran par case.
        assert_eq!(meta(&srv, [spot[0], spot[1] - tip as i32, spot[2]]) & 31, tip as u8);
        // L'engrais murit une case ; la cueillir la rend nue et donne un fruit.
        let mid = [spot[0], spot[1] - 1, spot[2]];
        srv.world.set(mid, HOZUKI_PLANT, 0);
        assert!(srv.fertilize(mid, HOZUKI_PLANT, 0));
        assert_eq!(meta(&srv, mid), HOZUKI_LIT);
        assert_eq!(shared::blocks::emit(HOZUKI_PLANT, HOZUKI_LIT), 14);
        assert_eq!(shared::blocks::emit(HOZUKI_PLANT, 0), 0);
        srv.clients.get_mut(&1).unwrap().inv[0] = None;
        assert!(srv.farm_use(1, mid, mid, HOZUKI_PLANT, HOZUKI_LIT));
        assert_eq!(meta(&srv, mid), 0);
        assert!(srv.drops.iter().any(|d| d.stack.id == items::HOZUKI_MI));
        assert!(!srv.farm_use(1, mid, mid, HOZUKI_PLANT, 0));
        // Le plafond retire, toute la colonne tombe ; les cases mures rendent leur fruit.
        srv.world.set(mid, HOZUKI_PLANT, HOZUKI_LIT);
        let ripe = (0..7).filter(|k| srv.world.get([spot[0], spot[1] - k, spot[2]]).is_some_and(|x| shared::blocks::is_hozuki(x.0) && x.1 & HOZUKI_LIT != 0)).count();
        srv.drops.clear();
        srv.world.set(roof, AIR, 0);
        srv.run_updates(12);
        assert!((0..7).all(|k| srv.world.get([spot[0], spot[1] - k, spot[2]]).is_some_and(|x| x.0 == AIR)));
        assert_eq!(srv.drops.iter().filter(|d| d.stack.id == items::HOZUKI_MI).count(), ripe);
        // Le fruit se mange : 2 points, 0,4 de satiete ; il se composte a 30 %.
        assert_eq!((items::meal(items::HOZUKI_MI), items::compost_chance(items::HOZUKI_MI)), (Some((2.0, 0.4)), 0.3));
        assert!(shared::blocks::climbable(HOZUKI) && items::place_block(HOZUKI as shared::items::Id).is_none());
    }

    /// D5e : le mosen se pose sur tout sauf l'air et tombe en objet quand son support s'en va ; les parois et les
    /// cloisons shoji, teintes ou non, ne laissent rien quand on les casse a la main.
    #[test]
    fn mosen_and_dyed_shoji() {
        use shared::dyes::{self, carpet, glass, pane};
        let (mut srv, c) = lab();
        let floor = [c[0], c[1] - 1, c[2]];
        let red = carpet(dyes::RED);
        let _rx = player(&mut srv, [c[0], c[1], c[2] + 3], Some(Stack::new(red, 8)));
        let dropped = |srv: &Server| srv.drops.iter().map(|d| (d.stack.id, d.stack.n)).collect::<Vec<_>>();
        srv.use_item(1, Some((floor, c)));
        assert_eq!(srv.world.get(c), Some((red, 0)));
        srv.world.set(floor, AIR, 0);
        srv.tick_updates();
        srv.tick_updates();
        assert_eq!(srv.world.get(c).map(|x| x.0), Some(AIR));
        assert_eq!(dropped(&srv), vec![(red, 1)], "sans support, le mosen tombe en objet");
        srv.drops.clear();
        // Sur une cloison teinte : il tient.
        srv.world.set(floor, pane(dyes::BLUE), 0);
        srv.world.set(c, red, 0);
        srv.tick_updates();
        srv.tick_updates();
        assert_eq!(srv.world.get(c).map(|x| x.0), Some(red));
        for b in [glass(dyes::RED), pane(dyes::RED), blocks::SHOJI, blocks::GLASS] {
            srv.world.set(c, b, 0);
            srv.break_block(c, true);
        }
        assert!(dropped(&srv).is_empty(), "le shoji se dechire : {:?}", dropped(&srv));
        // Sous un tambour, une paroi teinte sonne le hyoshigi, comme la paroi nue.
        assert_eq!((crate::signal::instrument(glass(dyes::RED)), crate::signal::instrument(pane(dyes::LIME)), crate::signal::instrument(blocks::SHOJI)), (3, 3, 3));
    }

    /// D5f : la poudre de shikkui tombe comme le sable, et durcit en shikkui des que l'eau la touche, dessus ou sur un
    /// cote ; posee dans l'eau, elle durcit aussitot ; lachee au-dessus d'un puits, elle durcit dans la premiere eau
    /// qu'elle rencontre. Le carreau d'Arita tourne son motif vers celui qui le pose.
    #[test]
    fn shikkui_powder_hardens_in_water() {
        use shared::dyes::{self, concrete, glazed, powder};
        let (mut srv, c) = lab();
        let floor = [c[0], c[1] - 1, c[2]];
        let (pw, hard) = (powder(dyes::RED), concrete(dyes::RED));
        let _rx = player(&mut srv, [c[0], c[1], c[2] + 3], Some(Stack::new(pw, 16)));
        let block = |srv: &Server, p: [i32; 3]| srv.world.get(p).map(|x| x.0);
        // Posee au sec, elle reste de la poudre.
        srv.use_item(1, Some((floor, c)));
        srv.run_updates(6);
        assert_eq!(srv.world.get(c), Some((pw, 0)));
        assert_eq!(srv.clients[&1].inv[0].map(|st| st.n), Some(15));
        // Sans appui, elle tombe et se repose plus bas, toujours en poudre.
        let high = add(c, [0, 4, 0]);
        srv.world.set(c, AIR, 0);
        srv.world.set(high, pw, 0);
        srv.run_updates(60);
        assert_eq!((block(&srv, high), block(&srv, c)), (Some(AIR), Some(pw)));
        // L'eau qui passe dessous ne compte pas ; celle d'un cote, si.
        assert!(!srv.powder_wet(c));
        srv.world.set(floor, WATER, 0);
        assert!(!srv.powder_wet(c));
        srv.world.set(floor, DIRT, 0);
        srv.world.updates.clear();
        srv.world.ticks.clear();
        srv.world.ticked.clear();
        let side = add(c, [1, 0, 0]);
        for d in [[2, 0, 0], [1, 0, 1], [1, 0, -1]] {
            srv.world.set(add(c, d), STONE, 0);
        }
        srv.world.set(side, WATER, 0);
        assert!(srv.powder_wet(c));
        srv.run_updates(2);
        assert_eq!(srv.world.get(c), Some((hard, 0)), "l'eau d'a cote la durcit");
        // L'eau au-dessus aussi.
        let (mut srv, c) = lab();
        let _rx = player(&mut srv, [c[0], c[1], c[2] + 3], Some(Stack::new(pw, 16)));
        let up = add(c, [0, 1, 0]);
        srv.world.set(c, pw, 0);
        for d in shared::signal::DIRS4 {
            srv.world.set(add(c, d), STONE, 0);
            srv.world.set(add(up, d), STONE, 0);
        }
        srv.run_updates(4);
        assert_eq!(block(&srv, c), Some(pw));
        srv.world.set(up, WATER, 0);
        srv.run_updates(2);
        assert_eq!(block(&srv, c), Some(hard), "l'eau du dessus la durcit");
        // Posee dans une case d'eau, elle durcit aussitot.
        let pool = add(c, [3, 0, 0]);
        for d in shared::signal::DIRS4 {
            srv.world.set(add(pool, d), STONE, 0);
        }
        srv.world.set(pool, WATER, 0);
        srv.world.updates.clear();
        srv.use_item(1, Some(([pool[0], pool[1] - 1, pool[2]], pool)));
        assert_eq!(srv.world.get(pool), Some((hard, 0)), "posee dans l'eau");
        // Lachee au-dessus d'un puits de trois cases d'eau : elle durcit a la surface, l'eau reste dessous.
        let (mut srv, c) = lab();
        for dy in 0..3 {
            let w = add(c, [0, dy, 0]);
            for d in shared::signal::DIRS4 {
                srv.world.set(add(w, d), STONE, 0);
            }
            srv.world.set(w, WATER, 0);
        }
        srv.world.updates.clear();
        srv.world.ticks.clear();
        srv.world.ticked.clear();
        srv.world.set(add(c, [0, 9, 0]), pw, 0);
        srv.run_updates(80);
        assert_eq!([0, 1, 2, 3, 9].map(|dy| block(&srv, add(c, [0, dy, 0]))), [Some(WATER), Some(WATER), Some(hard), Some(AIR), Some(AIR)]);
        assert!(srv.world.falling.is_empty() && srv.drops.is_empty());
        // Le sable, lui, coule jusqu'au fond... et le shikkui durci ne tombe plus.
        srv.world.set(add(c, [0, 1, 0]), AIR, 0);
        srv.world.set(c, AIR, 0);
        srv.run_updates(40);
        assert_eq!(block(&srv, add(c, [0, 2, 0])), Some(hard), "le shikkui tient en l'air");
        // Le carreau d'Arita regarde celui qui le pose : vers -Z quand on regarde vers +Z, vers -X vers +X.
        let (mut srv, c) = lab();
        let floor = [c[0], c[1] - 1, c[2]];
        let tile = glazed(dyes::BLUE);
        let _rx = player(&mut srv, [c[0], c[1], c[2] + 3], Some(Stack::new(tile, 8)));
        srv.use_item(1, Some((floor, c)));
        assert_eq!(srv.world.get(c), Some((tile, 3)));
        srv.clients.get_mut(&1).unwrap().yaw = std::f64::consts::FRAC_PI_2;
        let next = add(c, [1, 0, 0]);
        srv.use_item(1, Some(([next[0], next[1] - 1, next[2]], next)));
        assert_eq!(srv.world.get(next), Some((tile, 1)));
        // Sous un tambour : la pierre pour le raku, le carreau et le shikkui, le sable pour la poudre, la flute pour
        // l'argile.
        let ins = crate::signal::instrument;
        assert_eq!([ins(dyes::terracotta(dyes::RED)), ins(tile), ins(hard), ins(dyes::concrete_slab(dyes::RED)), ins(blocks::SUYAKI), ins(pw), ins(blocks::NENDO)], [1, 1, 1, 1, 1, 2, 5]);
    }

    /// Les grandes fleurs : deux cases, une seule fleur qu'on casse le haut ou le bas, une de plus a l'engrais ; les
    /// petales de sakura : jusqu'a quatre par case, autant d'objets a la casse, l'engrais en ajoute.
    /// Le gekka bijin s'ouvre a la nuit, se ferme au jour, et ses voisins pareils le suivent ; le kuro-higanbana
    /// fane qui le touche ; l'utsubokazura ne se multiplie pas ; les nobana s'ajoutent comme les petales.
    #[test]
    fn night_blossoms_and_the_black_lycoris() {
        use shared::flowers::*;
        let (mut srv, c) = lab();
        let near = add(c, [2, 0, 1]);
        srv.world.set(c, GEKKA, 0);
        srv.world.set(near, GEKKA, 0);
        srv.time = 0.25;
        srv.random_tick(c);
        assert_eq!((srv.world.get(c), srv.world.get(near)), (Some((GEKKA_TOJI, 0)), Some((GEKKA, 0))));
        srv.run_updates(30);
        assert_eq!(srv.world.get(near), Some((GEKKA_TOJI, 0)), "le voisin suit");
        srv.time = 0.75;
        srv.random_tick(near);
        srv.run_updates(30);
        assert_eq!((srv.world.get(c), srv.world.get(near)), (Some((GEKKA, 0)), Some((GEKKA, 0))));
        // Le kuro-higanbana : une seconde de fanaison a qui le touche.
        let rose = add(c, [-3, 0, 0]);
        srv.world.set(rose, KURO_HIGANBANA, 0);
        let _rx = player(&mut srv, rose, None);
        srv.tick_survival();
        assert_eq!(srv.clients[&1].effects.get(shared::effects::WITHER).map(|e| (e.amp, e.ticks <= 40)), Some((0, true)));
        // G40 : les creatures aussi ; la mitsubachi dans un gekka bijin eclos s'empoisonne ; nourrie d'un
        // kuro-higanbana, elle se fane au lieu de s'eprendre.
        use shared::effects::{POISON, WITHER};
        let at = |p: [i32; 3]| Vec3::new(p[0] as f64 + 0.5, p[1] as f64, p[2] as f64 + 0.5);
        let cow = srv.next_drop;
        srv.spawn_mob(shared::mobs::COW, at(rose), 0.0, 10.0);
        let bloom = add(c, [3, 0, -3]);
        srv.world.set(bloom, GEKKA, 0);
        let bee = srv.next_drop;
        srv.spawn_mob(shared::mobs::BEE, at(bloom), 0.0, 10.0);
        srv.tick_survival();
        let has = |srv: &Server, id: u32, k| srv.mobs.iter().find(|m| m.id == id).is_some_and(|m| m.fx.amp(k).is_some());
        assert!(has(&srv, cow, WITHER) && has(&srv, bee, POISON) && !has(&srv, bee, WITHER));
        let fed = srv.next_drop;
        srv.spawn_mob(shared::mobs::BEE, at(add(rose, [0, 0, 2])), 0.0, 10.0);
        let sel = srv.clients[&1].sel;
        srv.clients.get_mut(&1).unwrap().inv[sel] = Some(Stack::new(KURO_HIGANBANA, 2));
        srv.interact(1, fed);
        assert!(has(&srv, fed, WITHER), "nourrie d'un kuro-higanbana, elle se fane");
        assert_eq!(srv.clients[&1].inv[sel].map(|s| s.n), Some(1));
        assert!(!srv.fertilize(c, UTSUBOKAZURA, 0));
        let bed = add(c, [0, 0, 3]);
        srv.world.set(bed, NOBANA, 0);
        assert!(srv.fertilize(bed, NOBANA, 0));
        assert_eq!(srv.world.get(bed), Some((NOBANA, 1)));
    }

    #[test]
    fn tall_flowers_and_petals() {
        use shared::flowers::*;
        let (mut srv, c) = lab();
        let floor = [c[0], c[1] - 1, c[2]];
        let up = add(c, [0, 1, 0]);
        let _rx = player(&mut srv, [c[0], c[1], c[2] + 3], Some(Stack::new(HIMAWARI, 8)));
        let dropped = |srv: &Server| srv.drops.iter().map(|d| (d.stack.id, d.stack.n)).collect::<Vec<_>>();
        srv.use_item(1, Some((floor, c)));
        assert_eq!((srv.world.get(c), srv.world.get(up)), (Some((HIMAWARI, 0)), Some((HIMAWARI, UPPER))));
        assert!(srv.fertilize(c, HIMAWARI, 0));
        assert_eq!(dropped(&srv), vec![(HIMAWARI, 1)], "l'engrais en donne une");
        srv.drops.clear();
        srv.break_block(up, true);
        srv.tick_updates();
        assert_eq!(srv.world.get(c).map(|x| x.0), Some(AIR));
        assert_eq!(dropped(&srv), vec![(HIMAWARI, 1)], "le haut casse, une fleur");
        // Sans sol, les deux moities partent ; une fleur tombe.
        srv.drops.clear();
        srv.use_item(1, Some((floor, c)));
        srv.world.set(floor, AIR, 0);
        srv.tick_updates();
        srv.tick_updates();
        assert_eq!((srv.world.get(c).map(|x| x.0), srv.world.get(up).map(|x| x.0)), (Some(AIR), Some(AIR)));
        assert_eq!(dropped(&srv), vec![(HIMAWARI, 1)]);
        // Pas sous un bloc plein.
        srv.world.set(floor, DIRT, 0);
        srv.world.set(up, STONE, 0);
        srv.use_item(1, Some((floor, c)));
        assert_eq!(srv.world.get(c).map(|x| x.0), Some(AIR));
        srv.world.set(up, AIR, 0);
        // Les petales : un, puis un de plus pose dessus, puis l'engrais jusqu'a quatre, et au-dela un objet.
        srv.drops.clear();
        srv.clients.get_mut(&1).unwrap().inv[0] = Some(Stack::new(HANABIRA, 8));
        srv.use_item(1, Some((floor, c)));
        assert_eq!(srv.world.get(c).map(|x| (x.0, petal_count(x.1))), Some((HANABIRA, 1)));
        srv.use_item(1, Some((c, up)));
        assert_eq!(srv.world.get(c).map(|x| (x.0, petal_count(x.1))), Some((HANABIRA, 2)));
        assert_eq!(srv.clients[&1].inv[0].map(|s| s.n), Some(6));
        for _ in 0..3 {
            let m = srv.world.get(c).unwrap().1;
            srv.fertilize(c, HANABIRA, m);
        }
        assert_eq!(srv.world.get(c).map(|x| petal_count(x.1)), Some(4));
        assert_eq!(dropped(&srv), vec![(HANABIRA, 1)], "a quatre, l'engrais en fait tomber un");
        srv.drops.clear();
        srv.break_block(c, true);
        assert_eq!(dropped(&srv), vec![(HANABIRA, 4)]);
    }

    /// L'engrais sur l'herbe fait pousser les fleurs du biome : celles de la plaine dans la plaine, la kakitsubata au
    /// marais, aucune dans les dunes.
    #[test]
    fn fertilizer_grows_the_flowers_of_the_biome() {
        use shared::flowers::*;
        use shared::gen::Biome;
        let mut srv = Server::new(7, None);
        let seed = srv.world.graine();
        let plains = [TANPOPO, FLOWER, NAZUNA, NOJIGIKU, KIKYO, TSUBAKI, ONIYURI, SHIRAYURI, NADESHIKO];
        use shared::pays::Pays;
        for (biome, pays, allowed) in [(Biome::Plains, Pays::Plains, &plains[..]), (Biome::Swamp, Pays::Swamp, &[KAKITSUBATA][..]), (Biome::Desert, Pays::Desert, &[][..])] {
            // Le pays meme (la famille de la plaine compte aussi la prairie et la savane, qui ont leurs fleurs).
            let here = |x: i32, z: i32| shared::gen::column(seed, x, z).1 == biome && (!seed.deep() || shared::gen::pays_at(seed, x, z) == pays);
            let (x, z) = (-300..300)
                .flat_map(|i| (-300..300).map(move |j| (i * 16 + 8, j * 16 + 8)))
                .find(|(x, z)| (-7..=7).all(|d| here(x + d, z + d) && here(x + d, z - d)))
                .expect("un biome");
            for dz in -1..=1 {
                for dx in -1..=1 {
                    srv.world.ensure((x.div_euclid(16) + dx, z.div_euclid(16) + dz));
                }
            }
            let mut grown = std::collections::HashSet::new();
            for _ in 0..30 {
                for dz in -6..=6 {
                    for dx in -6..=6 {
                        srv.world.set([x + dx, 300, z + dz], GRASS, 0);
                        for dy in 1..=4 {
                            srv.world.set([x + dx, 300 + dy, z + dz], AIR, 0);
                        }
                    }
                }
                srv.fertilize([x, 300, z], GRASS, 0);
                for dz in -6..=6 {
                    for dx in -6..=6 {
                        let b = srv.world.get([x + dx, 301, z + dz]).map_or(AIR, |g| g.0);
                        if small(b) {
                            grown.insert(b);
                        }
                    }
                }
            }
            assert!(grown.iter().all(|b| allowed.contains(b)), "{biome:?} : {grown:?}");
            assert_eq!(grown.is_empty(), allowed.is_empty(), "{biome:?} : {grown:?}");
        }
    }

    #[test]
    fn fertilizer_and_compost() {
        let (mut srv, c) = lab();
        srv.world.set([c[0], c[1] - 1, c[2]], FARMLAND, 0);
        srv.world.set(c, SOY, 0);
        let _rx = player(&mut srv, [c[0] + 1, c[1], c[2]], Some(Stack::new(items::FERTILIZER, 4)));
        // Comme la poudre d'os : 2 a 5 stades par dose ; quatre doses suffisent toujours.
        for _ in 0..4 {
            let m = meta(&srv, c);
            srv.farm_use(1, c, c, SOY, m);
        }
        assert_eq!(crop_stage(meta(&srv, c)), CROP_RIPE, "quatre doses suffisent toujours");
        let ripe = meta(&srv, c);
        let before = srv.clients[&1].inv[0].map(|s| s.n);
        assert!(!srv.farm_use(1, c, c, SOY, ripe), "une plante mure n'en veut plus");
        assert_eq!(srv.clients[&1].inv[0].map(|s| s.n), before);
        let _ = srv.clients.get_mut(&1).map(|cl| cl.inv[0] = Some(Stack::new(items::BENTO, 1)));

        // Compost : un bento (100 %) fait toujours monter d'un cran ; au septieme, l'engrais est pret.
        let bin = [c[0] - 2, c[1], c[2]];
        srv.world.set(bin, COMPOSTER, 0);
        for step in 1..=7u8 {
            let _ = srv.clients.get_mut(&1).map(|cl| cl.inv[0] = Some(Stack::new(items::BENTO, 1)));
            let m = meta(&srv, bin);
            assert!(srv.farm_use(1, bin, bin, COMPOSTER, m));
            assert_eq!(meta(&srv, bin), step);
        }
        // Plein, il ne prend plus rien, et murit en vingt ticks (ComposterBlock.tick).
        let _ = srv.clients.get_mut(&1).map(|cl| cl.inv[0] = Some(Stack::new(items::BENTO, 1)));
        assert!(srv.farm_use(1, bin, bin, COMPOSTER, 7));
        assert_eq!(srv.clients[&1].inv[0].map(|s| s.n), Some(1), "rien n'est pris");
        srv.run_updates(19);
        assert_eq!(meta(&srv, bin), 7);
        srv.run_updates(1);
        assert_eq!(meta(&srv, bin), 8);
        let _ = srv.clients.get_mut(&1).map(|cl| cl.inv[0] = Some(Stack::new(STONE as shared::items::Id, 1)));
        assert!(srv.farm_use(1, bin, bin, COMPOSTER, 8));
        assert_eq!(meta(&srv, bin), 0);
        assert!(srv.drops.iter().any(|d| d.stack.id == items::FERTILIZER));
        assert!(!srv.farm_use(1, bin, bin, COMPOSTER, 0), "la pierre ne se composte pas");
    }

    #[test]
    fn meals_saturation_and_effects() {
        let (mut srv, c) = lab();
        let rx = player(&mut srv, c, Some(Stack::new(items::COOKED_MEAT, 2)));
        {
            let cl = srv.clients.get_mut(&1).unwrap();
            cl.hunger = 6.0;
            cl.saturation = 0.0;
        }
        srv.eat(1);
        let cl = &srv.clients[&1];
        assert_eq!((cl.hunger, cl.saturation), (14.0, 12.8));
        assert_eq!(cl.inv[0].map(|s| s.n), Some(1));

        // La saturation part avant la faim, un point par tick au plus (comme dans Minecraft).
        {
            let cl = srv.clients.get_mut(&1).unwrap();
            cl.exhaustion = 8.5;
        }
        srv.tick_survival();
        assert!((srv.clients[&1].saturation - 11.8).abs() < 0.01);
        srv.tick_survival();
        let cl = &srv.clients[&1];
        assert_eq!(cl.hunger, 14.0);
        assert!((cl.saturation - 10.8).abs() < 0.01, "saturation {}", cl.saturation);

        // Le fugu empoisonne ; le the vert guerit et rend son bol.
        {
            let cl = srv.clients.get_mut(&1).unwrap();
            cl.inv[0] = Some(Stack::new(items::FUGU, 1));
            cl.next_eat = Instant::now();
            cl.hunger = 10.0;
            cl.hp = 20.0;
        }
        srv.eat(1);
        assert_eq!(srv.clients[&1].effects.amp(shared::effects::POISON), Some(1), "poison II");
        for _ in 0..100 {
            srv.tick_survival();
        }
        assert!(srv.clients[&1].hp <= 17.0, "le poison ronge la vie : {}", srv.clients[&1].hp);
        {
            let cl = srv.clients.get_mut(&1).unwrap();
            cl.inv[0] = Some(Stack::new(items::GREEN_TEA, 1));
            cl.next_eat = Instant::now();
        }
        srv.eat(1);
        let cl = &srv.clients[&1];
        assert!(!cl.effects.has(shared::effects::POISON) && cl.effects.has(shared::effects::REGENERATION));
        assert_eq!(cl.inv[0].map(|s| s.id), Some(items::BOWL));
        drop(rx);
    }

    #[test]
    fn grill_is_fast_and_hearth_needs_no_fuel() {
        let (mut srv, c) = lab();
        // Fourneau et gril cote a cote, meme contenu : le gril finit deux fois plus vite.
        let (furnace, grill) = ([c[0], c[1], c[2]], [c[0] + 2, c[1], c[2]]);
        srv.world.set(furnace, FURNACE, 0);
        srv.world.set(grill, SMOKER, 0);
        for p in [furnace, grill] {
            let f = srv.world.furnaces.entry(p).or_default();
            f.input = Some(Stack::new(items::RAW_FISH, 1));
            f.fuel = Some(Stack::new(items::COAL, 1));
        }
        // Une fournee du kamado, a l'allure des essais ; le gril en fait autant en deux fois moins de temps.
        let half = (shared::temps::cuisson(items::RAW_FISH) * 0.6 / DT / srv.echelle()) as usize + 4;
        srv.vivre(4, |s| s.tick_furnaces());
        assert_eq!((meta(&srv, grill) & 1, meta(&srv, furnace) & 1), (1, 1), "allumes");
        srv.vivre(half, |s| s.tick_furnaces());
        assert_eq!(srv.world.furnaces[&grill].output.map(|s| s.id), Some(items::COOKED_SABA));
        assert!(srv.world.furnaces[&furnace].output.is_none());
        assert_eq!(meta(&srv, grill) & 1, 0, "plus rien a cuire : on couvre le feu");
        // Le gril refuse ce qui n'est pas de la cuisine.
        srv.world.furnaces.get_mut(&grill).unwrap().input = Some(Stack::new(items::NENDO_BALL, 1));
        srv.vivre(400, |s| s.tick_furnaces());
        assert_eq!(srv.world.furnaces[&grill].input.map(|s| s.id), Some(items::NENDO_BALL));
        // Le kamado ne fond pas le fer : il n'en brule meme pas son charbon ; il garde son sens en s'allumant pour l'argile.
        srv.world.set(furnace, FURNACE, shared::ro::meta(3, false));
        for (what, sort) in [(items::RAW_IRON, None), (items::NENDO_BALL, Some(items::KAWARA_HEN))] {
            srv.world.furnaces.insert(furnace, Default::default());
            let f = srv.world.furnaces.get_mut(&furnace).unwrap();
            f.input = Some(Stack::new(what, 2));
            f.fuel = Some(Stack::new(items::COAL, 1));
            srv.vivre(1600, |s| s.tick_furnaces());
            assert_eq!(srv.world.furnaces[&furnace].fuel.is_some(), sort.is_none());
            assert_eq!(meta(&srv, furnace), shared::ro::meta(3, sort.is_some()));
            // Neuf heures pour des tuiles.
            srv.vivre(3000, |s| s.tick_furnaces());
            assert_eq!(srv.world.furnaces[&furnace].output.map(|s| (s.id, s.n)), sort.map(|x| (x, 2)));
        }

        // Foyer irori : quatre aliments au plus, cuits en leur temps, sans rien bruler ; il reste allume.
        let hearth = [c[0] - 3, c[1], c[2]];
        srv.world.set(hearth, IRORI, 0);
        let _rx = player(&mut srv, [hearth[0] + 1, hearth[1], hearth[2]], Some(Stack::new(items::RAW_BIRD, 6)));
        assert!(!srv.farm_use(1, hearth, hearth, IRORI, 0), "eteint, il ne cuit rien");
        srv.world.set(hearth, IRORI, 1);
        for k in 0..6 {
            assert_eq!(srv.farm_use(1, hearth, hearth, IRORI, 1), k < 4);
        }
        assert_eq!(srv.clients[&1].inv[0].map(|s| s.n), Some(2), "quatre places seulement");
        assert_eq!(meta(&srv, hearth), 1);
        let cuit = (shared::temps::cuisson(items::RAW_BIRD) / DT / srv.echelle()) as usize;
        srv.tick_irori();
        srv.vivre(cuit - 2, |s| s.tick_irori());
        assert_eq!(srv.drops.iter().filter(|d| d.stack.id == items::YAKITORI).count(), 0);
        srv.vivre(6, |s| s.tick_irori());
        assert_eq!(srv.drops.iter().filter(|d| d.stack.id == items::YAKITORI).count(), 4);
        assert_eq!(meta(&srv, hearth), 1);
    }

    #[test]
    fn fishing_loot_is_mostly_fish() {
        let mut rng = Rng::new(3);
        let mut fish = 0;
        for _ in 0..2000 {
            let st = fishing_loot(&mut rng, 0);
            fish += matches!(st.id, items::RAW_FISH | items::RAW_SAKE | items::NETTAIGYO | items::FUGU) as u32;
        }
        assert!((1600..1800).contains(&fish), "environ 85 % de poisson : {fish} sur 2000");
    }
}
