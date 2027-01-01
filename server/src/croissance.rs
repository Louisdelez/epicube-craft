//! Ce qui pousse, comme dans Minecraft 26.3 (CropBlock, FarmBlock, SaplingBlock, SpreadingSnowyDirtBlock,
//! CactusBlock, SugarCaneBlock, MushroomBlock, BambooStalkBlock, SweetBerryBushBlock) :
//! - cultures et tiges : un tick aleatoire sur `1 / (25 / points + 1)` avec au moins 9 de lumiere brute sur la
//!   culture, le jour comme la nuit ; elles tombent si la lumiere descend sous 8 ;
//! - terre labouree : humidite de 0 a 7, remise a 7 par l'eau a 4 blocs (au meme niveau ou un au-dessus) ou par
//!   la pluie ; elle seche d'un cran par tick aleatoire, et redevient terre une fois seche et sans culture ;
//! - pousses : un tick sur 7 avec 9 de lumiere a l'instant, deux etapes avant l'arbre ;
//! - herbe : elle meurt sous un bloc plein ou de l'eau pleine, et gagne la terre voisine (4 essais, de 3 blocs
//!   plus bas a 1 plus haut) avec 9 de lumiere a l'instant ;
//! - cactus : age 0 a 15 a chaque tick ; a 15 il pousse d'un bloc (trois de haut au plus) ; a 8, une fleur
//!   peut eclore au sommet (1 chance sur 10, 1 sur 4 a pleine hauteur) ; il tombe si un bloc solide ou de la
//!   lave le touche de cote, et pique (1 point) ce qui le touche ;
//! - satokibi : meme horloge, trois de haut, au bord de l'eau ;
//! - champignons : un tick sur 25 ils s'etendent (5 au plus dans 9 x 3 x 9), a moins de 13 de lumiere, sur un
//!   bloc plein ;
//! - bambou : un tick sur 3, 16 de haut au plus, s'arrete parfois des 11 ;
//! - liane hozuki : son bout pousse vers le bas une fois sur dix, jusqu'a l'age 25 ; un fruit mur sur neuf ;
//! - liane tsuta : un tick sur 4, elle s'etend de cote, vers le haut ou vers le bas (voir `shared::tsuta`) ;
//! - theier : un tick sur 5, avec 9 de lumiere au-dessus.
use super::*;
use shared::blocks::*;
use shared::signal::DIRS4;
use shared::temps as vrai;

fn up(p: [i32; 3], dy: i32) -> [i32; 3] {
    [p[0], p[1] + dy, p[2]]
}

/// Les cultures que la terre labouree garde (la terre ne redevient pas terre sous elles).
pub(crate) fn keeps_farmland(b: B) -> bool {
    matches!(b, WHEAT | CARROT | SOY | KABU | STEM | SUIKA_STEM | KAGARI_NAE | UTSUBO_NAE) || shared::apport::culture_de(b)
}

impl Server {
    pub(crate) fn block_at(&self, p: [i32; 3]) -> (B, u8) {
        self.world.get(p).unwrap_or((AIR, 0))
    }

    /// FarmBlock.isNearWater : de l'eau a 4 blocs autour, au niveau de la terre ou un au-dessus.
    pub(crate) fn farm_water_near(&self, p: [i32; 3]) -> bool {
        (0..=1).any(|dy| (-4..=4).any(|dz| (-4..=4).any(|dx| self.block_at([p[0] + dx, p[1] + dy, p[2] + dz]).0 == WATER))) || self.bisse_arrose(p)
    }

    /// Une terre labouree au tick aleatoire.
    pub(crate) fn tick_farmland(&mut self, p: [i32; 3], m: u8) {
        // Sous la neige, elle ne seche pas.
        if self.block_at(up(p, 1)).0 == SNOW_LAYER {
            return;
        }
        let wet = self.farm_water_near(p) || self.precip_at(up(p, 1)) == crate::meteo::Precip::Rain;
        if wet {
            if m < 7 {
                self.world.set(p, FARMLAND, 7);
            }
            return;
        }
        let n = self.crans(vrai::TERRE_SECHE, 8) as u8;
        if n == 0 {
            return;
        }
        if m > 0 {
            self.world.set(p, FARMLAND, m.saturating_sub(n));
        } else if !keeps_farmland(self.block_at(up(p, 1)).0) {
            self.world.set(p, DIRT, 0);
        }
    }

    /// CropBlock.canSurvive : sur la terre labouree, avec 8 de lumiere brute (ou le ciel).
    pub(crate) fn crop_ok(&self, p: [i32; 3]) -> bool {
        self.block_at(up(p, -1)).0 == FARMLAND && self.bright(p, 8)
    }

    /// Un champignon tient sur un bloc plein, a moins de 13 de lumiere brute.
    pub(crate) fn mushroom_ok(&self, p: [i32; 3]) -> bool {
        // Sur l'humus fuyodo et le kinshi, a toute lumiere (l'etiquette `mushroom_grow_block`).
        let below = self.block_at(up(p, -1)).0;
        matches!(below, FUYODO | KINSHI) || opaque(below) && !self.bright(p, 13)
    }

    /// Le satokibi tient sur un satokibi, ou sur la terre ou le sable qui touche l'eau (ou la glace givree).
    pub(crate) fn cane_ok(&self, p: [i32; 3]) -> bool {
        let ground = up(p, -1);
        match self.block_at(ground).0 {
            SATOKIBI => true,
            GRASS | DIRT | SNOW | MOSS | SAND | FARMLAND => DIRS4.iter().any(|d| {
                let (b, m) = self.block_at([ground[0] + d[0], ground[1], ground[2] + d[2]]);
                b == WATER || (b == ICE && m > 0)
            }),
            _ => false,
        }
    }

    /// Le cactus tient sur le sable ou un cactus, sans rien de solide ni de lave sur ses cotes, sans liquide
    /// au-dessus.
    pub(crate) fn cactus_ok(&self, p: [i32; 3]) -> bool {
        let side_free = DIRS4.iter().all(|d| {
            let (b, m) = self.block_at([p[0] + d[0], p[1], p[2] + d[2]]);
            b != LAVA && !(blocks::solid(b, m) && shape(b) != Shape::Mat)
        });
        let below = self.block_at(up(p, -1)).0;
        let above = self.block_at(up(p, 1)).0;
        side_free && matches!(below, SAND | CACTUS) && !matches!(above, WATER | LAVA)
    }

    /// SpreadingSnowyDirtBlock.canBeGrass : rien qui arrete toute la lumiere au-dessus, ni de l'eau pleine.
    pub(crate) fn can_be_grass(&self, p: [i32; 3]) -> bool {
        let (b, m) = self.block_at(up(p, 1));
        if b == WATER && shared::liquide::pleine((b, m)) {
            return false;
        }
        crate::lumiere::damp(b) < 15
    }

    /// L'herbe (ou le kinshi) au tick aleatoire : elle meurt a l'ombre totale, ou gagne la terre voisine
    /// (SpreadingSnowyDirtBlock).
    pub(crate) fn tick_grass(&mut self, p: [i32; 3], b: B) {
        if !self.can_be_grass(p) {
            if self.arrive(vrai::HERBE_ETOUFFEE) {
                self.world.set(p, DIRT, 0);
            }
            return;
        }
        // Quarante-cinq cases autour : chacune est gagnee en un an ou deux.
        let essais = self.crans(vrai::HERBE / 45.0, 200);
        if essais == 0 {
            return;
        }
        // La lumiere coute cher a chercher : seulement s'il y a de la terre a gagner (presque jamais, dans un pre).
        let gagne: Vec<[i32; 3]> = (0..essais)
            .map(|_| [p[0] + self.rng.range(0, 3) - 1, p[1] + self.rng.range(0, 5) - 3, p[2] + self.rng.range(0, 3) - 1])
            .collect::<Vec<_>>()
            .into_iter()
            .filter(|q| self.block_at(*q).0 == DIRT && self.can_be_grass(*q) && self.block_at(up(*q, 1)).0 != WATER)
            .collect();
        if !gagne.is_empty() && self.bright_now(up(p, 1), 9) {
            for q in gagne {
                self.world.set(q, b, 0);
            }
        }
    }

    /// Une pousse avance d'une etape (bit 3 de la meta) ; a la seconde, c'est un arbre.
    /// La pousse vit ses annees : la moitie pour devenir un baliveau, la moitie pour devenir un arbre.
    pub(crate) fn pousse_d_arbre(&mut self, p: [i32; 3], b: B, m: u8) {
        let Some(essence) = shared::woods::sapling_of(b) else { return };
        let n = self.crans(vrai::arbre(essence) / 2.0, 2);
        if n > 0 {
            self.advance_tree(p, m);
        }
        if n > 1 && m & 8 == 0 && self.block_at(p).0 == b {
            self.advance_tree(p, m | 8);
        }
    }

    pub(crate) fn advance_tree(&mut self, p: [i32; 3], m: u8) {
        let Some((b, _)) = self.world.get(p) else { return };
        if m & 8 == 0 {
            self.world.set(p, b, m | 8);
        } else {
            self.grow_tree(p);
        }
    }

    /// Le cactus au tick aleatoire (CactusBlock.randomTick).
    pub(crate) fn tick_cactus(&mut self, p: [i32; 3], m: u8) {
        self.grandir(p, m, CACTUS, vrai::CACTUS / 16.0, 48, Server::cactus_pousse);
    }

    /// Ce qui pousse par le haut : autant de crans qu'il s'en est passe, le bloc neuf prenant la suite de l'ancien.
    pub(crate) fn grandir(&mut self, mut p: [i32; 3], mut m: u8, b: B, cran: f64, max: u32, pousse: fn(&mut Server, [i32; 3], u8)) {
        for _ in 0..self.crans(cran, max) {
            pousse(self, p, m);
            if self.block_at(up(p, 1)).0 == b {
                p = up(p, 1);
            }
            m = match self.block_at(p) {
                (x, m) if x == b => m,
                _ => return,
            };
        }
    }

    fn cactus_pousse(&mut self, p: [i32; 3], m: u8) {
        let top = up(p, 1);
        if self.block_at(top).0 != AIR {
            return;
        }
        let age = m & 15;
        let mut tall = 1;
        while self.block_at(up(p, -tall)).0 == CACTUS {
            tall += 1;
            if tall == 3 && age == 15 {
                return;
            }
        }
        if age == 8 {
            // La fleur ne tient que la ou un cactus tiendrait.
            let fits = DIRS4.iter().all(|d| {
                let (b, bm) = self.block_at([top[0] + d[0], top[1], top[2] + d[2]]);
                b != LAVA && !(blocks::solid(b, bm) && shape(b) != Shape::Mat)
            });
            let odds = if tall >= 3 { 0.25 } else { 0.1 };
            if fits && self.rng.d() <= odds {
                self.world.set(top, CACTUS_FLOWER, 0);
            }
        } else if age == 15 && tall < 3 {
            self.world.set(top, CACTUS, 0);
            self.world.set(p, CACTUS, m & !15);
            return;
        }
        if age < 15 {
            self.world.set(p, CACTUS, (m & !15) | (age + 1));
        }
    }

    /// Le satokibi au tick aleatoire (SugarCaneBlock.randomTick).
    pub(crate) fn tick_cane(&mut self, p: [i32; 3], m: u8) {
        self.grandir(p, m, SATOKIBI, vrai::CANNE / 16.0, 48, Server::canne_pousse);
    }

    fn canne_pousse(&mut self, p: [i32; 3], m: u8) {
        if self.block_at(up(p, 1)).0 != AIR {
            return;
        }
        let mut tall = 1;
        while self.block_at(up(p, -tall)).0 == SATOKIBI {
            tall += 1;
        }
        if tall >= 3 {
            return;
        }
        if m & 15 == 15 {
            self.world.set(up(p, 1), SATOKIBI, 0);
            self.world.set(p, SATOKIBI, m & !15);
        } else {
            self.world.set(p, SATOKIBI, m + 1);
        }
    }

    /// Un champignon au tick aleatoire (MushroomBlock.randomTick) : il s'etend s'il n'y en a pas deja cinq autour.
    pub(crate) fn tick_mushroom(&mut self, p: [i32; 3], b: B) {
        for _ in 0..self.crans(vrai::CHAMPIGNON, 5) {
            self.champignon_essaime(p, b);
        }
    }

    pub(crate) fn champignon_essaime(&mut self, p: [i32; 3], b: B) {
        let mut left = 5;
        for dy in -1..=1 {
            for dz in -4..=4 {
                for dx in -4..=4 {
                    if self.block_at([p[0] + dx, p[1] + dy, p[2] + dz]).0 == b {
                        left -= 1;
                        if left <= 0 {
                            return;
                        }
                    }
                }
            }
        }
        let mut here = p;
        let mut q = self.jitter(p);
        for _ in 0..4 {
            if self.block_at(q).0 == AIR && self.mushroom_ok(q) {
                here = q;
            }
            q = self.jitter(here);
        }
        if self.block_at(q).0 == AIR && self.mushroom_ok(q) {
            self.world.set(q, b, 0);
        }
    }

    /// Un akita-buki de 2 a 5 de haut au pied `base`, tourne vers `dir` (BigDripleafBlock.placeWithRandomHeight) :
    /// il prend la place de l'air, de l'eau et du fuki, et raccourcit sous un plafond.
    pub(crate) fn grow_akitabuki(&mut self, base: [i32; 3], dir: u8) {
        let world = &self.world;
        let h = shared::fuki::grown_height(&mut self.rng, |k| base[1] + k < world.plafond() && world.get(up(base, k)).is_some_and(|x| shared::fuki::room(x.0)));
        for k in 0..h {
            self.world.set(up(base, k), if k + 1 < h { AKITABUKI_E } else { AKITABUKI }, dir);
        }
        // La moitie haute du fuki, au-dessus d'un akita-buki d'un seul bloc.
        if self.world.get(up(base, h)).is_some_and(|x| x.0 == FUKI) {
            self.world.set(up(base, h), AIR, 0);
        }
    }

    /// Une tache de mousse autour de `origin`, l'air au-dessus d'une mousse (la tache `moss_patch_bonemeal` de
    /// Minecraft, VegetationPatchFeature) : un rectangle de 2 ou 3 cases de rayon de chaque cote, sans ses coins,
    /// ses bords une fois sur quatre de moins ; dans chaque colonne, le sol sous l'air le plus proche (cinq cases au
    /// plus) devient mousse s'il est de pierre, de terre ou de liane hozuki ; puis, six fois sur dix, de quoi
    /// pousser dessus (moss_vegetation) : un satsuki en fleurs 4 fois sur 96, un satsuki 7 fois, un tapis de mousse
    /// 25 fois, des herbes 50 fois, des hautes herbes 10 fois.
    pub(crate) fn moss_patch(&mut self, origin: [i32; 3]) {
        let xr = self.rng.range(1, 3) + 1;
        let zr = self.rng.range(1, 3) + 1;
        let block = |s: &Self, q: [i32; 3]| s.world.get(q);
        let replaceable = |b: B| matches!(b, STONE | SLATE | DIRT | GRASS | SNOW | MOSS | HOZUKI | HOZUKI_PLANT);
        let mut surface = Vec::new();
        for dx in -xr..=xr {
            for dz in -zr..=zr {
                let (x_edge, z_edge) = (dx.abs() == xr, dz.abs() == zr);
                if x_edge && z_edge || (x_edge || z_edge) && self.rng.f() > 0.75 {
                    continue;
                }
                let mut q = [origin[0] + dx, origin[1], origin[2] + dz];
                let mut i = 0;
                while i < 5 && block(self, q).is_some_and(|x| x.0 == AIR) {
                    q[1] -= 1;
                    i += 1;
                }
                let mut i = 0;
                while i < 5 && block(self, q).is_some_and(|x| x.0 != AIR) {
                    q[1] += 1;
                    i += 1;
                }
                let below = up(q, -1);
                let Some((bb, bm)) = block(self, below) else { continue };
                if block(self, q).is_some_and(|x| x.0 == AIR) && blocks::sturdy_up(bb, bm) {
                    if bb != MOSS {
                        if !replaceable(bb) {
                            continue;
                        }
                        self.world.set(below, MOSS, 0);
                    }
                    surface.push(q);
                }
            }
        }
        for q in surface {
            if self.rng.f() >= 0.6 {
                continue;
            }
            let k = self.rng.range(0, 96);
            if k < 4 {
                self.world.set(q, SATSUKI_HANA, 0);
            } else if k < 11 {
                self.world.set(q, SATSUKI, 0);
            } else if k < 36 {
                self.world.set(q, MOSS_CARPET, 0);
            } else if k < 86 {
                self.world.set(q, TALLGRASS, 0);
            } else if self.world.get(up(q, 1)).is_some_and(|x| x.0 == AIR) {
                self.world.set(q, KAYA, 0);
                self.world.set(up(q, 1), KAYA, shared::flowers::UPPER);
            }
        }
    }

    /// L'etat du coeur de kodama en `p` : deracine sans ses deux buches de yanagi, endormi le jour, eveille la nuit
    /// (CreakingHeartBlock et son entite, qui le revoit a chaque tick ; ici, chaque seconde).
    pub(crate) fn kodama_state(&mut self, p: [i32; 3], m: u8) {
        let get = |q: [i32; 3]| self.world.get(q).map_or(AIR, |x| x.0);
        let rooted = shared::kodama::rooted(&get, p, m);
        let want = shared::kodama::wanted(rooted, shared::terre::jour(self.dim) && if shared::terre::globe(self.dim) { self.soleil_en(p) < 0.0 } else { shared::kodama::night(self.time) });
        if want != shared::kodama::state(m) {
            self.world.set(p, KODAMA, shared::kodama::with_state(m, want));
        }
        // Eveille, il garde son kodama (voir `mobs::kodama`).
        if want == shared::kodama::AWAKE {
            self.kodama_guard(p);
        }
        if rooted {
            self.world.schedule(p, KODAMA, 20, 0);
        }
    }

    /// Le tapis du haut sur le tapis de haigoke en `p` (createTopperWithSideChance) : chaque pan possible, une fois
    /// sur deux, ou tous si `all` (l'engrais) ; le tapis du bas devient haut de ces cotes.
    pub(crate) fn haigoke_topper(&mut self, p: [i32; 3], m: u8, all: bool) -> bool {
        let world = &self.world;
        let rng = &mut self.rng;
        let get = |q: [i32; 3]| world.get(q).unwrap_or((AIR, 0));
        let Some(top) = shared::haigoke::topper(&get, p, m, &mut || all || rng.f() < 0.5) else { return false };
        self.world.set(up(p, 1), HAIGOKE_SHIKI_UE, top);
        let get = |q: [i32; 3]| self.world.get(q).unwrap_or((AIR, 0));
        let n = shared::haigoke::updated(&get, p, HAIGOKE_SHIKI, m, false);
        self.world.set(p, HAIGOKE_SHIKI, n);
        true
    }

    /// Une tache de haigoke autour de `origin`, l'air au-dessus d'une haigoke (la tache `pale_moss_patch_bonemeal`) :
    /// 2 ou 3 cases de rayon, de la vegetation six fois sur dix ; ses tapis montent contre les murs.
    pub(crate) fn haigoke_patch(&mut self, origin: [i32; 3]) {
        let out = {
            let world = &self.world;
            let get = |q: [i32; 3]| world.get(q).unwrap_or((STONE, 0));
            shared::haigoke::patch(&get, origin, &mut self.rng, (1, 2), HAIGOKE, 0.6, &shared::haigoke::vegetation)
        };
        for (q, b, _) in out {
            match b {
                HAIGOKE_SHIKI => {
                    let get = |x: [i32; 3]| self.world.get(x).unwrap_or((AIR, 0));
                    let m = shared::haigoke::updated(&get, q, b, 0, true);
                    self.world.set(q, b, m);
                    self.haigoke_topper(q, m, false);
                }
                KAYA => {
                    if self.world.get(up(q, 1)).is_some_and(|x| x.0 == AIR) {
                        self.world.set(q, KAYA, 0);
                        self.world.set(up(q, 1), KAYA, shared::flowers::UPPER);
                    }
                }
                _ => {
                    self.world.set(q, b, 0);
                }
            }
        }
    }

    /// Un pas au hasard d'un champignon qui s'etend.
    fn jitter(&mut self, from: [i32; 3]) -> [i32; 3] {
        let dx = self.rng.range(0, 3) - 1;
        let dy = self.rng.range(0, 2) - self.rng.range(0, 2);
        let dz = self.rng.range(0, 3) - 1;
        [from[0] + dx, from[1] + dy, from[2] + dz]
    }

    /// Le bambou au tick aleatoire : 16 de haut au plus ; la tige nouvelle s'arrete (bit 3) une fois sur quatre
    /// des 11 de haut, et toujours a 16.
    pub(crate) fn tick_bamboo(&mut self, p: [i32; 3], m: u8) {
        self.grandir(p, m, BAMBOO, vrai::BAMBOU, 16, Server::bambou_pousse);
    }

    fn bambou_pousse(&mut self, p: [i32; 3], m: u8) {
        if m & BAMBOO_STOP != 0 || self.block_at(up(p, 1)).0 != AIR || !self.bright(up(p, 1), 9) {
            return;
        }
        let tall = self.bamboo_below(p) + 1;
        if tall < 16 {
            self.grow_bamboo(p, tall);
        }
    }

    /// La liane tsuta au tick aleatoire : une fois sur quatre, si la regle le permet, elle s'etend (voir
    /// `shared::tsuta::spread`).
    pub(crate) fn tick_vine(&mut self, p: [i32; 3], m: u8) {
        if !self.game.on(shared::gamerules::SPREAD_VINES) {
            return;
        }
        // (Six sens possibles, tires au hasard.)
        let mut m = m;
        for _ in 0..self.crans(vrai::LIERRE / 6.0, 48) {
            self.lierre_court(p, m);
            m = match self.block_at(p) {
                (TSUTA, m) => m,
                _ => return,
            };
        }
    }

    fn lierre_court(&mut self, p: [i32; 3], m: u8) {
        let world = &self.world;
        let get = |q: [i32; 3]| world.get(q).unwrap_or((AIR, 0));
        if let Some((q, n)) = shared::tsuta::spread(&get, p, m, &mut self.rng, self.world.plancher().max(-(1 << 20)), self.world.plafond()) {
            if self.world.get(q).is_some() {
                self.world.set(q, TSUTA, n);
            }
        }
    }

    /// Le bout d'une liane hozuki au tick aleatoire (GrowingPlantHeadBlock.randomTick) : avant 25, une fois sur dix,
    /// il pousse d'une case dans l'air du dessous, un cran plus vieux, mur une fois sur neuf (0,11).
    pub(crate) fn tick_hozuki(&mut self, mut p: [i32; 3], m: u8) {
        let mut m = m;
        for _ in 0..self.crans(vrai::HOZUKI, 26) {
            self.hozuki_descend(p, m);
            if self.block_at(up(p, -1)).0 != HOZUKI {
                return;
            }
            p = up(p, -1);
            m = self.block_at(p).1;
        }
    }

    fn hozuki_descend(&mut self, p: [i32; 3], m: u8) {
        let age = m & 31;
        if age >= HOZUKI_AGE_MAX || p[1] < 1 {
            return;
        }
        let below = up(p, -1);
        if self.block_at(below).0 == AIR && self.world.get(below).is_some() {
            let lit = if self.rng.f() < 0.11 { HOZUKI_LIT } else { 0 };
            self.world.set(below, HOZUKI, age + 1 | lit);
        }
    }

    /// Bambous sous `p` (jusqu'a 16).
    pub(crate) fn bamboo_below(&self, p: [i32; 3]) -> i32 {
        let mut n = 0;
        while n < 16 && self.block_at(up(p, -n - 1)).0 == BAMBOO {
            n += 1;
        }
        n
    }

    /// Ajoute une tige au-dessus de `p`, ou la colonne fait `tall` de haut (BambooStalkBlock.growBamboo) : la
    /// nouvelle prend de petites feuilles, ou de grandes si la tige du dessous en a deja, et alors les feuilles
    /// descendent d'un cran (petites sous les grandes, plus rien en dessous) ; elle est epaisse des que la colonne
    /// a trois tiges ; elle arrete la colonne a 16, et une fois sur quatre des 12.
    pub(crate) fn grow_bamboo(&mut self, p: [i32; 3], tall: i32) {
        let (b0, m0) = self.block_at(p);
        let (b1, m1) = self.block_at(up(p, -1));
        let (b2, m2) = self.block_at(up(p, -2));
        let mut leaves = 0;
        if tall >= 1 {
            if b1 != BAMBOO || bamboo_leaves(m1) == 0 {
                leaves = BAMBOO_SMALL;
            } else {
                leaves = BAMBOO_LARGE;
                if b2 == BAMBOO {
                    self.world.set(up(p, -1), BAMBOO, (m1 & !6) | BAMBOO_SMALL << 1);
                    self.world.set(up(p, -2), BAMBOO, m2 & !6);
                }
            }
        }
        let thick = (b0 == BAMBOO && m0 & BAMBOO_THICK != 0) || b2 == BAMBOO;
        let stop = (tall >= 11 && self.rng.d() < 0.25) || tall == 15;
        self.world.set(up(p, 1), BAMBOO, bamboo_meta(thick, leaves, stop));
    }

    /// La pousse de bambou au tick aleatoire (BambooSaplingBlock) : une fois sur trois, sous le ciel ou une
    /// lumiere de 9, elle sort sa premiere tige.
    pub(crate) fn tick_takenoko(&mut self, p: [i32; 3]) {
        if self.block_at(up(p, 1)).0 == AIR && self.bright(up(p, 1), 9) && self.arrive(vrai::TAKENOKO) {
            self.grow_takenoko(p);
            let m = self.block_at(up(p, 1)).1;
            self.tick_bamboo(up(p, 1), m);
        }
    }

    /// La pousse sort une tige a petites feuilles et devient elle-meme une tige fine.
    pub(crate) fn grow_takenoko(&mut self, p: [i32; 3]) {
        self.world.set(up(p, 1), BAMBOO, bamboo_meta(false, BAMBOO_SMALL, false));
        self.world.set(p, BAMBOO, 0);
    }

    /// Le kombu tient sur un kombu, ou sur le dessus plein d'un bloc (KelpBlock.canSurvive).
    pub(crate) fn kelp_ok(&self, p: [i32; 3]) -> bool {
        let (b, m) = self.block_at(up(p, -1));
        blocks::is_kelp(b, m) || (b != WATER && opaque(b))
    }

    /// Le kombu au tick aleatoire (GrowingPlantHeadBlock) : seul le sommet pousse, 14 % des ticks, jusqu'a
    /// l'age 25, dans une source d'eau au-dessus.
    pub(crate) fn tick_kelp(&mut self, p: [i32; 3], m: u8) {
        let age = m - blocks::KELP;
        for k in 0..self.crans(vrai::KOMBU, 25) as u8 {
            let top = up(p, k as i32 + 1);
            if age + k >= 25 || !shared::liquide::pleine(self.block_at(top)) {
                return;
            }
            self.world.set(top, WATER, blocks::KELP + age + k + 1);
        }
    }

    /// Coupe le kombu en `p` et tout ce qui pousse au-dessus : l'eau reste, les tiges tombent en objets.
    pub(crate) fn cut_kelp(&mut self, p: [i32; 3], harvest: bool) {
        let mut q = p;
        let mut n = 0;
        while self.world.get(q).is_some_and(|(b, m)| blocks::is_kelp(b, m)) {
            self.world.set(q, WATER, 0);
            n += 1;
            q = up(q, 1);
        }
        // La tige coupee ne rend rien en creatif ; celles du dessus tombent toujours.
        let drops = if harvest { n } else { n - 1 };
        if drops > 0 && self.game.on(shared::gamerules::BLOCK_DROPS) {
            let at = Vec3::new(p[0] as f64 + 0.5, p[1] as f64 + 0.5, p[2] as f64 + 0.5);
            for _ in 0..drops {
                self.spawn_drop(at, Vec3::new(0.0, 1.0, 0.0), shared::items::Stack::new(KOMBU as shared::items::Id, 1), 0.4);
            }
        }
    }

    /// L'amamo tient sur le dessus plein d'un bloc ; le haut du grand sur son bas, le bas sous son haut
    /// (SeagrassBlock et TallSeagrassBlock.canSurvive).
    pub(crate) fn amamo_ok(&self, p: [i32; 3], m: u8) -> bool {
        let (b, bm) = self.block_at(up(p, -1));
        let ground = b != WATER && opaque(b);
        match m {
            AMAMO_HIGH => (b, bm) == (WATER, AMAMO_LOW),
            AMAMO_LOW => ground && self.block_at(up(p, 1)) == (WATER, AMAMO_HIGH),
            _ => ground,
        }
    }

    /// Coupe l'amamo en `p` (et l'autre moitie du grand) : l'eau reste ; aux ciseaux, un brin, deux pour le grand.
    pub(crate) fn cut_amamo(&mut self, p: [i32; 3], harvest: bool) {
        let (_, m) = self.block_at(p);
        let low = if m == AMAMO_HIGH { up(p, -1) } else { p };
        let tall = matches!(m, AMAMO_LOW | AMAMO_HIGH);
        for q in [low, up(low, 1)].into_iter().take(1 + tall as usize) {
            if blocks::is_amamo(self.block_at(q).0, self.block_at(q).1) {
                self.world.set(q, WATER, 0);
            }
        }
        if harvest && self.game.on(shared::gamerules::BLOCK_DROPS) {
            let meta = if tall { AMAMO_LOW } else { AMAMO_SHORT };
            let ench = self.dig_ench;
            let loot = shared::items::drops_by(AMAMO, meta, &mut self.rng, ench, self.dig_tool);
            let at = Vec3::new(p[0] as f64 + 0.5, p[1] as f64 + 0.5, p[2] as f64 + 0.5);
            for st in loot {
                self.spawn_drop(at, Vec3::new(0.0, 1.0, 0.0), st, 0.4);
            }
        }
    }

    /// La poudre d'os dans l'eau (BoneMealItem.growWaterPlant) : depuis une source d'eau, 128 essais qui s'ecartent
    /// au hasard d'autant plus qu'ils sont tardifs (un pas tous les seize), sans traverser de bloc plein ; chaque
    /// source d'eau atteinte prend un amamo s'il y tient, et un amamo atteint grandit une fois sur dix.
    pub(crate) fn grow_sea_plants(&mut self, start: [i32; 3]) -> bool {
        if !shared::liquide::pleine(self.block_at(start)) {
            return false;
        }
        'tries: for i in 0..128 {
            let mut q = start;
            for _ in 0..i / 16 {
                let dy = (self.rng.range(0, 3) as i32 - 1) * self.rng.range(0, 3) as i32 / 2;
                q = [q[0] + self.rng.range(0, 3) as i32 - 1, q[1] + dy, q[2] + self.rng.range(0, 3) as i32 - 1];
                let (b, _) = self.block_at(q);
                if b != WATER && blocks::solid(b, 0) {
                    continue 'tries;
                }
            }
            match self.block_at(q) {
                x if shared::liquide::pleine(x) && self.amamo_ok(q, AMAMO_SHORT) => {
                    self.world.set(q, WATER, AMAMO_SHORT);
                }
                (WATER, AMAMO_SHORT) if self.rng.range(0, 10) == 0 => {
                    self.grow_amamo(q);
                }
                _ => {}
            }
        }
        true
    }

    /// Le petit amamo devient grand si une source d'eau est au-dessus (SeagrassBlock.performBonemeal).
    pub(crate) fn grow_amamo(&mut self, p: [i32; 3]) -> bool {
        if self.block_at(p) != (WATER, AMAMO_SHORT) || !shared::liquide::pleine(self.block_at(up(p, 1))) {
            return false;
        }
        self.world.set(p, WATER, AMAMO_LOW);
        self.world.set(up(p, 1), WATER, AMAMO_HIGH);
        true
    }

    /// Le cactus touche-t-il la boite (`pos` aux pieds, demi-largeur `hw`, hauteur `h`) ? On se pique des qu'on
    /// entre dans sa case : il est rentre d'un seizieme.
    pub(crate) fn touches_cactus(&self, pos: Vec3, hw: f64, h: f64) -> bool {
        self.touches_block(pos, hw, h, CACTUS) || self.touches_block(pos, hw, h, shared::apport::SAGUARO)
    }

    /// La boite (`pos` aux pieds, demi-largeur `hw`, hauteur `h`) entre-t-elle dans une case du bloc `b` ?
    pub(crate) fn touches_block(&self, pos: Vec3, hw: f64, h: f64, b: B) -> bool {
        const E: f64 = 1e-7;
        let (x0, x1) = ((pos.x - hw + E).floor() as i32, (pos.x + hw - E).floor() as i32);
        let (y0, y1) = ((pos.y + E).floor() as i32, (pos.y + h - E).floor() as i32);
        let (z0, z1) = ((pos.z - hw + E).floor() as i32, (pos.z + hw - E).floor() as i32);
        self.world.box_has([x0, y0, z0], [x1, y1, z1], b)
    }

    /// Une culture ancienne grandit d'un age (TorchflowerCropBlock, PitcherCropBlock.grow) : la pousse de kagaribibana
    /// s'ouvre en kagaribibana a l'age 2 ; la pousse d'utsubokazura (son bas en `p`) monte sur deux blocs a l'age 3,
    /// s'il y a de l'air au-dessus, et ne grandit qu'avec 8 de lumiere. Faux si elle ne peut pas.
    pub(crate) fn grow_ancient(&mut self, p: [i32; 3]) -> bool {
        let (b, m) = self.block_at(p);
        match b {
            KAGARI_NAE if m >= 1 => {
                self.world.set(p, shared::flowers::KAGARIBIBANA, 0);
            }
            KAGARI_NAE => {
                self.world.set(p, KAGARI_NAE, m + 1);
            }
            UTSUBO_NAE if m & DOOR_UPPER == 0 && m & 7 < UTSUBO_RIPE && self.bright(p, 8) => {
                let age = (m & 7) + 1;
                let top = up(p, 1);
                if age >= UTSUBO_DOUBLE {
                    match self.block_at(top) {
                        (AIR, _) => {}
                        (UTSUBO_NAE, tm) if tm & DOOR_UPPER != 0 => {}
                        _ => return false,
                    }
                    self.world.set(top, UTSUBO_NAE, age | DOOR_UPPER);
                }
                self.world.set(p, UTSUBO_NAE, age);
            }
            _ => return false,
        }
        true
    }

    /// La pousse d'utsubokazura tient-elle (PitcherCropBlock.canSurvive, DoublePlantBlock) : le bas sur la terre
    /// labouree, avec 8 de lumiere, et coiffe de son haut des l'age 3 ; le haut sur son bas.
    pub(crate) fn utsubo_holds(&self, p: [i32; 3], m: u8) -> bool {
        if m & DOOR_UPPER != 0 {
            return matches!(self.block_at(up(p, -1)), (UTSUBO_NAE, bm) if bm & DOOR_UPPER == 0);
        }
        let top_ok = m & 7 < UTSUBO_DOUBLE || matches!(self.block_at(up(p, 1)), (UTSUBO_NAE, tm) if tm & DOOR_UPPER != 0);
        self.crop_ok(p) && top_ok
    }

    /// La boite (`pos` aux pieds, demi-largeur `hw`, hauteur `h`) est-elle dans un buisson de kokemomo qui pique
    /// (d'age 1 au moins, SweetBerryBushBlock.entityInside) ?
    pub(crate) fn in_thorns(&self, pos: Vec3, hw: f64, h: f64) -> bool {
        const E: f64 = 1e-7;
        let (x0, x1) = ((pos.x - hw + E).floor() as i32, (pos.x + hw - E).floor() as i32);
        let (y0, y1) = ((pos.y + E).floor() as i32, (pos.y + h - E).floor() as i32);
        let (z0, z1) = ((pos.z - hw + E).floor() as i32, (pos.z + hw - E).floor() as i32);
        (y0..=y1).any(|y| (z0..=z1).any(|z| (x0..=x1).any(|x| matches!(self.block_at([x, y, z]), (KOKEMOMO | shared::apport::AGAVE | shared::apport::FIGUIER, 1..)))))
    }

    /// La nuit du gekka bijin : le ciel, sans compter la pluie, assombri d'au moins 4 (Level.isDarkOutside).
    pub(crate) fn blossom_night(&self) -> bool {
        use std::f64::consts::{PI, TAU};
        let d0 = (self.time.rem_euclid(1.0) - 0.25).rem_euclid(1.0);
        let angle = (d0 * 2.0 + 0.5 - (d0 * PI).cos() / 2.0) / 3.0;
        let d2 = 0.5 + 2.0 * (angle * TAU).cos().clamp(-0.25, 0.25);
        ((1.0 - d2) * 11.0) as u8 >= 4
    }

    /// Le gekka bijin (EyeblossomBlock), au tick au hasard ou a celui qu'un voisin lui envoie : sur la terre des
    /// hommes, il s'ouvre a la nuit et se ferme au jour ; quand il change, les gekka bijin pareils a trois blocs
    /// (deux en hauteur) changent a leur tour, apres 5 a 10 ticks par bloc d'ecart.
    pub(crate) fn tick_blossom(&mut self, p: [i32; 3], b: B, long: bool) {
        use shared::flowers::{GEKKA, GEKKA_TOJI};
        let open = b == GEKKA;
        if !shared::terre::jour(self.dim) || (if shared::terre::globe(self.dim) { self.soleil_en(p) < -0.05 } else { self.blossom_night() }) == open {
            return;
        }
        self.world.set(p, if open { GEKKA_TOJI } else { GEKKA }, 0);
        // G40 : son long au tick du hasard, court a la suite d'un voisin (EyeblossomBlock.Type).
        self.sound(p, shared::proto::sound::GEKKA, if open { 2 } else { 0 } + if long { 0 } else { 1 });
        for dy in -2..=2 {
            for dz in -3..=3 {
                for dx in -3..=3 {
                    let q = [p[0] + dx, p[1] + dy, p[2] + dz];
                    if q != p && self.world.get(q).is_some_and(|x| x.0 == b) {
                        let d = ((dx * dx + dy * dy + dz * dz) as f64).sqrt();
                        let delay = self.rng.range((d * 5.0) as i32, (d * 10.0) as i32 + 1);
                        self.world.schedule(q, b, delay as u64, 0);
                    }
                }
            }
        }
    }

    /// Une pousse ou un bloc qui ne tient plus tombe ; renvoie vrai si `b` est l'un de ceux que l'on verifie ici.
    pub(crate) fn plant_holds(&self, p: [i32; 3], b: B) -> Option<bool> {
        let ok = match b {
            CACTUS => self.cactus_ok(p),
            shared::apport::SAGUARO => self.saguaro_tient(p),
            SATOKIBI => self.cane_ok(p),
            SHIITAKE | BENITENGU => self.mushroom_ok(p),
            WHEAT | CARROT | SOY | KABU | STEM | SUIKA_STEM | KAGARI_NAE => self.crop_ok(p),
            KOKEMOMO => items::support_ok(b, self.block_at(up(p, -1)).0),
            _ => return None,
        };
        Some(ok)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;

    /// Un sol de pierre a l'air libre, 13 x 13, en altitude ; les chunks voisins sont charges.
    fn lab() -> (Server, [i32; 3]) {
        let mut srv = Server::new(7, None);
        // Ces essais mesurent l'ancienne regle des stades, celle de Minecraft, qui reste le repli de `vrai_vivant`
        // (la vraie terre et les vraies cultures ont leurs essais dans `terroir`).
        srv.game.0[shared::gamerules::VRAI_VIVANT] = 0;
        for dz in -1..=1 {
            for dx in -1..=1 {
                srv.world.ensure((dx, dz));
            }
        }
        for dz in -6..=6 {
            for dx in -6..=6 {
                srv.world.set([8 + dx, 300, 8 + dz], STONE, 0);
                for dy in 1..=20 {
                    srv.world.set([8 + dx, 300 + dy, 8 + dz], AIR, 0);
                }
            }
        }
        srv.time = 0.25;
        srv.weather = crate::meteo::Weather::default();
        srv.world.updates.clear();
        (srv, [8, 301, 8])
    }

    /// Couvre d'un toit de pierre la zone du labo, a `y`.
    fn roof(srv: &mut Server, y: i32) {
        for dz in -6..=6 {
            for dx in -6..=6 {
                srv.world.set([8 + dx, y, 8 + dz], STONE, 0);
            }
        }
    }

    fn get(srv: &Server, p: [i32; 3]) -> (B, u8) {
        srv.world.get(p).unwrap()
    }

    #[test]
    fn farmland_keeps_moisture_and_dries_out() {
        let (mut srv, c) = lab();
        let soil = [c[0], c[1] - 1, c[2]];
        srv.world.set(soil, FARMLAND, 7);
        // Sans eau ni pluie : un cran par jour, puis la terre.
        srv.temps.hasard = Some(vrai::TERRE_SECHE);
        let (mut eau, mut jours) = (7, 0);
        while get(&srv, soil).0 == FARMLAND {
            srv.tick_farmland(soil, eau);
            let m = get(&srv, soil).1;
            assert!(m <= eau, "elle ne se mouille pas toute seule");
            (eau, jours) = (m, jours + 1);
        }
        assert!((3..=30).contains(&jours), "{jours} jours");
        assert_eq!(get(&srv, soil).0, DIRT, "seche et nue : redevient terre");
        // Sous une culture, elle reste labouree.
        srv.world.set(soil, FARMLAND, 0);
        srv.world.set(c, WHEAT, 0);
        srv.tick_farmland(soil, 0);
        assert_eq!(get(&srv, soil), (FARMLAND, 0));
        // L'eau a 4 blocs, ou un bloc plus haut, l'humecte ; a 5, non.
        srv.world.set([soil[0] + 5, soil[1], soil[2]], WATER, 0);
        srv.tick_farmland(soil, 0);
        assert_eq!(get(&srv, soil).1, 0);
        srv.world.set([soil[0] - 4, soil[1] + 1, soil[2]], WATER, 0);
        srv.tick_farmland(soil, 0);
        assert_eq!(get(&srv, soil).1, 7);
        // La pluie aussi, a ciel ouvert, la ou il pleut.
        srv.world.set([soil[0] - 4, soil[1] + 1, soil[2]], AIR, 0);
        srv.world.set(soil, FARMLAND, 0);
        srv.weather.rain = true;
        let rains = srv.precip_at(c) == crate::meteo::Precip::Rain;
        srv.tick_farmland(soil, 0);
        assert_eq!(get(&srv, soil).1 == 7, rains);
    }

    #[test]
    fn crops_need_light() {
        let (mut srv, c) = lab();
        srv.temps.hasard = Some(vrai::STADE);
        let soil = [c[0], c[1] - 1, c[2]];
        srv.world.set(soil, FARMLAND, 7);
        srv.world.set(c, WHEAT, 0);
        roof(&mut srv, c[1] + 2);
        // Dans le noir, sous un toit et entoure de murs : rien ne pousse.
        for dz in -6..=6 {
            for dx in -6..=6 {
                if dx == -6 || dx == 6 || dz == -6 || dz == 6 {
                    for dy in 0..2 {
                        srv.world.set([8 + dx, c[1] + dy, 8 + dz], STONE, 0);
                    }
                }
            }
        }
        assert!(!srv.bright(c, 9));
        for _ in 0..400 {
            srv.random_tick(c);
        }
        assert_eq!(crop_stage(get(&srv, c).1), 0, "pas de pousse sous 9 de lumiere");
        // Une lanterne a cote (14 - 1 = 13) : elle pousse.
        srv.world.set([c[0] + 1, c[1], c[2]], TORCH, 0);
        for _ in 0..400 {
            srv.random_tick(c);
        }
        assert_eq!(crop_stage(get(&srv, c).1), CROP_RIPE);
        // La lanterne enlevee, le riz ne tient plus (moins de 8) et tombe au premier changement voisin.
        srv.world.set([c[0] + 1, c[1], c[2]], AIR, 0);
        srv.run_updates(1);
        assert_eq!(get(&srv, c).0, AIR);
    }

    #[test]
    fn saplings_take_two_steps() {
        let (mut srv, c) = lab();
        srv.temps.hasard = Some(vrai::AN);
        srv.world.set([c[0], c[1] - 1, c[2]], DIRT, 0);
        srv.world.set(c, SAPLING, 0);
        srv.advance_tree(c, 0);
        assert_eq!(get(&srv, c), (SAPLING, 8), "premiere etape");
        srv.advance_tree(c, 8);
        assert_eq!(get(&srv, c).0, shared::woods::log(shared::woods::SAKURA), "puis l'arbre");
        // La nuit, sans lanterne, une pousse n'avance pas ; le jour, si.
        let p = [c[0] - 4, c[1], c[2] - 4];
        srv.world.set([p[0], p[1] - 1, p[2]], DIRT, 0);
        srv.world.set(p, SAPLING, 0);
        srv.time = 0.75;
        for _ in 0..300 {
            srv.random_tick(p);
        }
        assert_eq!(get(&srv, p), (SAPLING, 0), "la nuit, le ciel n'eclaire plus assez");
        srv.time = 0.25;
        for _ in 0..300 {
            srv.random_tick(p);
        }
        assert_eq!(get(&srv, p).0, shared::woods::log(shared::woods::SAKURA));
    }

    #[test]
    fn cactus_grows_flowers_breaks_and_pricks() {
        let (mut srv, c) = lab();
        srv.world.set([c[0], c[1] - 1, c[2]], SAND, 0);
        srv.world.set(c, CACTUS, 0);
        // Un cran d'age tous les ans ou presque ; au seizieme, un bloc de plus.
        srv.temps.hasard = Some(vrai::CACTUS / 16.0);
        let mut ans = 0;
        while get(&srv, [c[0], c[1] + 1, c[2]]).0 != CACTUS {
            let age = get(&srv, c).1;
            srv.tick_cactus(c, age);
            assert!(get(&srv, c).1 >= age || get(&srv, c).1 == 0);
            ans += 1;
        }
        assert!((5..=40).contains(&ans), "{ans} ans pour un metre");
        assert_eq!(get(&srv, c), (CACTUS, 0));
        // Trois de haut au plus (une fleur peut tout de meme eclore au sommet).
        for _ in 0..400 {
            for dy in 0..4 {
                let p = [c[0], c[1] + dy, c[2]];
                if get(&srv, p).0 == CACTUS {
                    srv.tick_cactus(p, get(&srv, p).1);
                }
            }
        }
        assert_eq!(get(&srv, [c[0], c[1] + 2, c[2]]).0, CACTUS);
        assert_ne!(get(&srv, [c[0], c[1] + 3, c[2]]).0, CACTUS);
        // Fleur : au huitieme age, une chance sur 4 a pleine hauteur.
        let mut flowers = 0;
        for _ in 0..400 {
            let top = [c[0], c[1] + 3, c[2]];
            srv.world.set(top, AIR, 0);
            srv.cactus_pousse([c[0], c[1] + 2, c[2]], 8);
            flowers += (get(&srv, top).0 == CACTUS_FLOWER) as i32;
        }
        assert!((70..130).contains(&flowers), "{flowers} fleurs sur 400");
        // Un bloc pose contre lui le fait tomber.
        srv.world.set([c[0] + 1, c[1] + 2, c[2]], PLANKS, 0);
        srv.run_updates(1);
        assert_ne!(get(&srv, [c[0], c[1] + 2, c[2]]).0, CACTUS);
        assert!(srv.tombes(CACTUS as shared::items::Id) > 0);
        // Il ne se pose ni hors du sable, ni contre un bloc.
        assert!(!srv.cactus_ok([c[0] - 3, c[1], c[2]]));
        // Il pique qui le touche : on entre d'un seizieme dans sa case.
        let at = Vec3::new(c[0] as f64 - 0.3 + 0.05, c[1] as f64, c[2] as f64 + 0.5);
        assert!(srv.touches_cactus(at, 0.3, 1.8));
        assert!(!srv.touches_cactus(at - Vec3::new(0.1, 0.0, 0.0), 0.3, 1.8));
        let (tx, _rx) = mpsc::channel();
        let mut cl = Client::new(tx, at.to_array());
        cl.ready = true;
        srv.clients.insert(1, cl);
        srv.tick_survival();
        assert!(srv.clients[&1].hp < 20.0, "pique");
    }

    /// D6g : le buisson de kokemomo grandit une fois sur cinq, se cueille (il revient a l'age 1), et pique qui y
    /// bouge, s'il a plus de l'age 0.
    #[test]
    fn kokemomo_grows_gives_berries_and_pricks() {
        let (mut srv, c) = lab();
        srv.temps.hasard = Some(0.259 * vrai::AIRELLE);
        srv.world.set([c[0], c[1] - 1, c[2]], GRASS, 0);
        let (mut grew, n) = (0, 5000);
        for _ in 0..n {
            srv.world.set(c, KOKEMOMO, 0);
            srv.random_tick(c);
            grew += (get(&srv, c).1 == 1) as u32;
        }
        assert!((grew as f64 / n as f64 - 0.2).abs() < 0.02, "{grew}");
        // Sur la pierre, il ne tient pas.
        assert_eq!(srv.plant_holds(c, KOKEMOMO), Some(true));
        srv.world.set([c[0] + 2, c[1] - 1, c[2]], STONE, 0);
        assert_eq!(srv.plant_holds([c[0] + 2, c[1], c[2]], KOKEMOMO), Some(false));
        // Il pique : 1 point a qui y bouge, rien a qui s'y tient immobile ou au buisson d'age 0.
        let at = Vec3::new(c[0] as f64 + 0.5, c[1] as f64, c[2] as f64 + 0.5);
        let (tx, _rx) = mpsc::channel();
        let mut cl = Client::new(tx, at.to_array());
        cl.ready = true;
        srv.clients.insert(1, cl);
        srv.tick_survival();
        assert_eq!(srv.clients[&1].hp, 20.0, "immobile");
        srv.world.set(c, KOKEMOMO, 2);
        srv.clients.get_mut(&1).unwrap().pos[0] += 0.05;
        srv.tick_survival();
        assert!(srv.clients[&1].hp < 20.0, "pique");
        assert!(srv.in_thorns(at, 0.3, 1.8));
        srv.world.set(c, KOKEMOMO, 0);
        assert!(!srv.in_thorns(at, 0.3, 1.8));
    }

    #[test]
    fn satokibi_needs_water_and_stops_at_three() {
        let (mut srv, c) = lab();
        srv.temps.hasard = Some(vrai::CANNE / 4.0);
        let ground = [c[0], c[1] - 1, c[2]];
        srv.world.set(ground, SAND, 0);
        assert!(!srv.cane_ok(c), "sans eau a cote du pied");
        srv.world.set([ground[0] + 1, ground[1], ground[2]], WATER, 0);
        assert!(srv.cane_ok(c));
        srv.world.set(c, SATOKIBI, 0);
        for _ in 0..200 {
            for dy in 0..4 {
                let p = [c[0], c[1] + dy, c[2]];
                if get(&srv, p).0 == SATOKIBI {
                    srv.random_tick(p);
                }
            }
        }
        let tall = (0..4).take_while(|dy| get(&srv, [c[0], c[1] + dy, c[2]]).0 == SATOKIBI).count();
        assert_eq!(tall, 3);
        // L'eau partie, tout tombe au premier changement.
        srv.world.set([ground[0] + 1, ground[1], ground[2]], SAND, 0);
        srv.run_updates(2);
        assert_eq!(get(&srv, c).0, AIR);
    }

    #[test]
    fn mushrooms_spread_in_the_shade_up_to_five() {
        let (mut srv, c) = lab();
        srv.temps.hasard = Some(vrai::CHAMPIGNON / 25.0);
        // A ciel ouvert, un champignon ne tient pas.
        assert!(!srv.mushroom_ok(c));
        roof(&mut srv, c[1] + 1);
        for dz in -6..=6 {
            for dx in -6..=6 {
                if dx == -6 || dx == 6 || dz == -6 || dz == 6 {
                    srv.world.set([8 + dx, c[1], 8 + dz], STONE, 0);
                }
            }
        }
        assert!(srv.mushroom_ok(c));
        srv.world.set(c, SHIITAKE, 0);
        for _ in 0..200_000 {
            let p = [c[0] + srv.rng.range(-5, 6), c[1], c[2] + srv.rng.range(-5, 6)];
            if get(&srv, p).0 == SHIITAKE {
                srv.random_tick(p);
            }
        }
        let n = (-5..=5).flat_map(|dz| (-5..=5).map(move |dx| (dx, dz))).filter(|(dx, dz)| get(&srv, [c[0] + dx, c[1], c[2] + dz]).0 == SHIITAKE).count();
        assert!((5..=16).contains(&n), "{n} shiitake : ils s'etendent, sans en accumuler plus de cinq par voisinage");
    }

    #[test]
    fn grass_dies_in_the_dark_and_spreads_in_the_light() {
        let (mut srv, c) = lab();
        srv.temps.hasard = Some(vrai::HERBE);
        let g = [c[0], c[1] - 1, c[2]];
        srv.world.set(g, GRASS, 0);
        for dx in 1..=2 {
            srv.world.set([g[0] + dx, g[1], g[2]], DIRT, 0);
        }
        for _ in 0..200 {
            srv.tick_grass(g, GRASS);
        }
        assert_eq!(get(&srv, [g[0] + 1, g[1], g[2]]).0, GRASS, "l'herbe gagne la terre voisine");
        srv.world.set(c, STONE, 0);
        srv.tick_grass(g, GRASS);
        assert_eq!(get(&srv, g).0, DIRT, "sous un bloc plein, elle meurt");
        // L'engrais sur l'herbe fait jaillir herbes et fleurs autour.
        let field = [c[0] - 4, c[1] - 1, c[2] - 4];
        for dz in -2..=2 {
            for dx in -2..=2 {
                srv.world.set([field[0] + dx, field[1], field[2] + dz], GRASS, 0);
            }
        }
        assert!(srv.fertilize(field, GRASS, 0));
        let plant = |b: B| b == TALLGRASS || shared::flowers::small(b);
        let plants = (-2..=2).flat_map(|dz| (-2..=2).map(move |dx| (dx, dz))).filter(|(dx, dz)| plant(get(&srv, [field[0] + dx, field[1] + 1, field[2] + dz]).0)).count();
        assert!(plants >= 5, "{plants} plantes");
    }

    #[test]
    fn kombu_grows_in_water_and_is_cut() {
        let (mut srv, c) = lab();
        srv.temps.hasard = Some(vrai::KOMBU / 5.0);
        // Un bassin de 3 x 3, profond de 6, plein de sources.
        for y in c[1]..c[1] + 6 {
            for dz in -1..=1 {
                for dx in -1..=1 {
                    srv.world.set([c[0] + dx, y, c[2] + dz], WATER, 0);
                }
            }
        }
        for y in c[1] - 1..c[1] + 7 {
            for dz in -2..=2 {
                for dx in -2..=2 {
                    if dx == -2 || dx == 2 || dz == -2 || dz == 2 || y == c[1] - 1 {
                        srv.world.set([c[0] + dx, y, c[2] + dz], STONE, 0);
                    }
                }
            }
        }
        srv.run_updates(20);
        // Le kombu se pose sur le fond, dans une source.
        assert!(srv.kelp_ok(c));
        srv.world.set(c, WATER, KELP + 20);
        srv.run_updates(20);
        assert_eq!(get(&srv, c), (WATER, KELP + 20), "l'eau a kombu reste une source pleine");
        // Il pousse par le sommet jusqu'a l'age 25, ou jusqu'a la surface.
        for _ in 0..400 {
            for dy in 0..6 {
                let p = [c[0], c[1] + dy, c[2]];
                let (b, m) = get(&srv, p);
                if is_kelp(b, m) && !is_kelp(get(&srv, up(p, 1)).0, get(&srv, up(p, 1)).1) {
                    srv.tick_kelp(p, m);
                }
            }
        }
        let tall = (0..7).take_while(|dy| { let (b, m) = get(&srv, [c[0], c[1] + dy, c[2]]); is_kelp(b, m) }).count();
        assert_eq!(tall, 6, "de l'age 20 a 25 : six tiges, jusqu'en haut du bassin");
        assert_eq!(get(&srv, [c[0], c[1] + 5, c[2]]).1, KELP + 25);
        // Couper la deuxieme tige : elle et celles du dessus tombent, l'eau reste.
        srv.cut_kelp([c[0], c[1] + 1, c[2]], true);
        assert_eq!(get(&srv, [c[0], c[1] + 1, c[2]]), (WATER, 0));
        assert_eq!(get(&srv, [c[0], c[1] + 5, c[2]]), (WATER, 0));
        assert!(is_kelp(get(&srv, c).0, get(&srv, c).1));
        assert_eq!(srv.drops.iter().filter(|d| d.stack.id == KOMBU as shared::items::Id).count(), 5);
        // Le fond retire : le kombu se detache.
        srv.world.set([c[0], c[1] - 1, c[2]], WATER, 0);
        srv.run_updates(2);
        assert!(!is_kelp(get(&srv, c).0, get(&srv, c).1));
        // Le nori : le kombu cuit, un point vite mange, neuf en bloc combustible.
        assert_eq!(shared::craft::smelt(KOMBU as shared::items::Id), Some(shared::items::NORI));
        assert_eq!(shared::items::meal(shared::items::NORI), Some((1.0, 0.6)));
        assert_eq!(shared::items::eat_time(shared::items::NORI), 0.8);
        assert!(shared::craft::fuel(NORI_BLOCK as shared::items::Id) > 0.0);
    }

    #[test]
    fn amamo_grows_and_is_sheared() {
        let (mut srv, c) = lab();
        // Un bassin de 5 x 5, profond de 3, plein de sources, sur un fond de pierre.
        for y in c[1] - 1..c[1] + 4 {
            for dz in -3i32..=3 {
                for dx in -3i32..=3 {
                    let rim = dx.abs() == 3 || dz.abs() == 3 || y == c[1] - 1;
                    srv.world.set([c[0] + dx, y, c[2] + dz], if rim { STONE } else { WATER }, 0);
                }
            }
        }
        srv.run_updates(20);
        // La poudre d'os sur le fond fait pousser l'amamo alentour, dans les sources.
        assert!(srv.grow_sea_plants(c));
        let grown = (-2..=2).flat_map(|dx| (-2..=2).map(move |dz| (dx, dz))).filter(|&(dx, dz)| is_amamo(get(&srv, [c[0] + dx, c[1], c[2] + dz]).0, get(&srv, [c[0] + dx, c[1], c[2] + dz]).1)).count();
        assert!(grown >= 10, "{grown}");
        srv.run_updates(20);
        assert!(is_amamo(get(&srv, c).0, get(&srv, c).1), "l'eau a amamo reste une source pleine");
        // Le petit devient grand sous une source.
        srv.world.set(c, WATER, AMAMO_SHORT);
        srv.world.set(up(c, 1), WATER, 0);
        assert!(srv.grow_amamo(c));
        assert_eq!((get(&srv, c), get(&srv, up(c, 1))), ((WATER, AMAMO_LOW), (WATER, AMAMO_HIGH)));
        // Sans ciseaux, il ne rend rien ; aux ciseaux, deux brins pour le grand.
        let before = srv.drops.len();
        srv.cut_amamo(up(c, 1), true);
        assert_eq!((get(&srv, c), get(&srv, up(c, 1))), ((WATER, 0), (WATER, 0)));
        assert_eq!(srv.drops.len(), before);
        srv.world.set(c, WATER, AMAMO_LOW);
        srv.world.set(up(c, 1), WATER, AMAMO_HIGH);
        srv.dig_tool = Some(shared::items::SHEARS);
        srv.cut_amamo(c, true);
        srv.dig_tool = None;
        assert_eq!(srv.drops.iter().filter(|d| d.stack.id == AMAMO).map(|d| d.stack.n).sum::<u8>(), 2);
        // Le fond retire, l'amamo disparait.
        let q = [c[0] + 1, c[1], c[2] + 1];
        srv.world.set(q, WATER, AMAMO_SHORT);
        srv.world.set(up(q, -1), WATER, 0);
        srv.run_updates(4);
        let (b, m) = get(&srv, q);
        assert!(!is_amamo(b, m), "{b} {m}");
        assert_eq!(shared::items::name(AMAMO), "Amamo");
    }
}
