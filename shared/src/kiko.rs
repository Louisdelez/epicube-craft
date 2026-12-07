//! G88 : le pays de la surface comme Minecraft le choisit en generation 4 : au plus proche point du climat
//! (OverworldBiomeBuilder, Climate.RTree).
//!
//! Le constructeur des pays de Minecraft decoupe le climat en boites : cinq bandes de temperature et d'humidite, sept
//! d'erosion, les continentalites des champignons, des fosses, des mers, des cotes et des terres proches, moyennes et
//! lointaines, et treize tranches de bizarrerie (milieu, hautes terres, pics, basses terres, vallees). Chaque boite
//! porte un pays tire de ses tables (le milieu et ses variantes, les plateaux et leurs variantes, les terres battues
//! des vents, les plages, les badlands, les pics, les pentes), aux profondeurs 0 et 1. Toutes vont dans un arbre R de
//! dix-neuf branches, bati comme celui de Minecraft (la dimension qui coute le moins a chaque etage) ; le pays d'une
//! colonne est celui de la boite la plus proche de son climat (somme des carres des ecarts, au dix-millieme), a la
//! profondeur 0. A egalite, la premiere boite de l'arbre l'emporte : Minecraft garde le dernier resultat, ce qui ferait
//! dependre les egalites de l'ordre ou les chunks se font.
use crate::pays::Pays::{self, *};

/// Une plage du climat, au dix-millieme (Climate.Parameter).
type P = (i64, i64);

const fn q(v: f32) -> i64 {
    (v * 10000.0) as i64
}

const fn span(a: f32, b: f32) -> P {
    (q(a), q(b))
}

const fn join(a: P, b: P) -> P {
    (a.0, b.1)
}

const fn point(v: f32) -> P {
    (q(v), q(v))
}

const FULL_RANGE: P = span(-1.0, 1.0);
const TEMPS: [P; 5] = [span(-1.0, -0.45), span(-0.45, -0.15), span(-0.15, 0.2), span(0.2, 0.55), span(0.55, 1.0)];
const HUMIDS: [P; 5] = [span(-1.0, -0.35), span(-0.35, -0.1), span(-0.1, 0.1), span(0.1, 0.3), span(0.3, 1.0)];
const EROSIONS: [P; 7] = [span(-1.0, -0.78), span(-0.78, -0.375), span(-0.375, -0.2225), span(-0.2225, 0.05), span(0.05, 0.45), span(0.45, 0.55), span(0.55, 1.0)];
const FROZEN_RANGE: P = TEMPS[0];
const UNFROZEN_RANGE: P = join(TEMPS[1], TEMPS[4]);
const MUSHROOM_FIELDS_CONTINENTALNESS: P = span(-1.2, -1.05);
const DEEP_OCEAN_CONTINENTALNESS: P = span(-1.05, -0.455);
const OCEAN_CONTINENTALNESS: P = span(-0.455, -0.19);
const COAST_CONTINENTALNESS: P = span(-0.19, -0.11);
const INLAND_CONTINENTALNESS: P = span(-0.11, 0.55);
const NEAR_INLAND_CONTINENTALNESS: P = span(-0.11, 0.03);
const MID_INLAND_CONTINENTALNESS: P = span(0.03, 0.3);
const FAR_INLAND_CONTINENTALNESS: P = span(0.3, 1.0);

const OCEANS: [[Pays; 5]; 2] = [[DeepFrozenOcean, DeepColdOcean, DeepOcean, DeepLukewarmOcean, WarmOcean], [FrozenOcean, ColdOcean, Ocean, LukewarmOcean, WarmOcean]];
const MIDDLE: [[Pays; 5]; 5] = [
    [SnowyPlains, SnowyPlains, SnowyPlains, SnowyTaiga, Taiga],
    [Plains, Plains, Forest, Taiga, OldGrowthSpruceTaiga],
    [FlowerForest, Plains, Forest, BirchForest, DarkForest],
    [Savanna, Savanna, Forest, Jungle, Jungle],
    [Desert, Desert, Desert, Desert, Desert],
];
const MIDDLE_VARIANT: [[Option<Pays>; 5]; 5] = [
    [Some(IceSpikes), None, Some(SnowyTaiga), None, None],
    [Some(DappledForest), None, None, None, Some(OldGrowthPineTaiga)],
    [Some(SunflowerPlains), None, None, Some(OldGrowthBirchForest), None],
    [None, None, Some(Plains), Some(SparseJungle), Some(BambooJungle)],
    [None, None, None, None, None],
];
const PLATEAU: [[Pays; 5]; 5] = [
    [SnowyPlains, SnowyPlains, SnowyPlains, SnowyTaiga, SnowyTaiga],
    [Meadow, Meadow, Forest, Taiga, OldGrowthSpruceTaiga],
    [Meadow, Meadow, Meadow, Meadow, PaleGarden],
    [SavannaPlateau, SavannaPlateau, Forest, Forest, Jungle],
    [Badlands, Badlands, Badlands, WoodedBadlands, WoodedBadlands],
];
const PLATEAU_VARIANT: [[Option<Pays>; 5]; 5] = [
    [Some(IceSpikes), None, None, None, None],
    [Some(CherryGrove), None, Some(Meadow), Some(Meadow), Some(OldGrowthPineTaiga)],
    [Some(CherryGrove), Some(CherryGrove), Some(Forest), Some(BirchForest), None],
    [None, None, None, None, None],
    [Some(ErodedBadlands), Some(ErodedBadlands), None, None, None],
];
const SHATTERED: [[Option<Pays>; 5]; 5] = [
    [Some(WindsweptGravellyHills), Some(WindsweptGravellyHills), Some(WindsweptHills), Some(WindsweptForest), Some(WindsweptForest)],
    [Some(WindsweptGravellyHills), Some(WindsweptGravellyHills), Some(WindsweptHills), Some(WindsweptForest), Some(WindsweptForest)],
    [Some(WindsweptHills), Some(WindsweptHills), Some(WindsweptHills), Some(WindsweptForest), Some(WindsweptForest)],
    [None, None, None, None, None],
    [None, None, None, None, None],
];

/// Les boites du climat de la surface, dans l'ordre de Minecraft : temperature, humidite, continentalite, erosion,
/// profondeur, bizarrerie, decalage.
struct Builder {
    out: Vec<([P; 7], Pays)>,
}

impl Builder {
    fn surface(&mut self, t: P, h: P, c: P, e: P, w: P, biome: Pays) {
        self.out.push(([t, h, c, e, point(0.0), w, point(0.0)], biome));
        self.out.push(([t, h, c, e, point(1.0), w, point(0.0)], biome));
    }

    fn pick_middle_biome(&self, ti: usize, hi: usize, weirdness: P) -> Pays {
        if weirdness.1 < 0 {
            return MIDDLE[ti][hi];
        }
        MIDDLE_VARIANT[ti][hi].unwrap_or(MIDDLE[ti][hi])
    }

    fn pick_middle_biome_or_badlands_if_hot(&self, ti: usize, hi: usize, weirdness: P) -> Pays {
        if ti == 4 {
            self.pick_badlands_biome(hi, weirdness)
        } else {
            self.pick_middle_biome(ti, hi, weirdness)
        }
    }

    fn pick_middle_biome_or_badlands_if_hot_or_slope_if_cold(&self, ti: usize, hi: usize, weirdness: P) -> Pays {
        if ti == 0 {
            self.pick_slope_biome(ti, hi, weirdness)
        } else {
            self.pick_middle_biome_or_badlands_if_hot(ti, hi, weirdness)
        }
    }

    fn maybe_pick_windswept_savanna_biome(&self, ti: usize, hi: usize, weirdness: P, under: Pays) -> Pays {
        if ti > 1 && hi < 4 && weirdness.1 >= 0 {
            WindsweptSavanna
        } else {
            under
        }
    }

    fn pick_shattered_coast_biome(&self, ti: usize, hi: usize, weirdness: P) -> Pays {
        let b = if weirdness.1 >= 0 { self.pick_middle_biome(ti, hi, weirdness) } else { self.pick_beach_biome(ti, hi) };
        self.maybe_pick_windswept_savanna_biome(ti, hi, weirdness, b)
    }

    fn pick_beach_biome(&self, ti: usize, _hi: usize) -> Pays {
        match ti {
            0 => SnowyBeach,
            4 => Desert,
            _ => Beach,
        }
    }

    fn pick_badlands_biome(&self, hi: usize, weirdness: P) -> Pays {
        if hi < 2 {
            if weirdness.1 < 0 {
                Badlands
            } else {
                ErodedBadlands
            }
        } else if hi < 3 {
            Badlands
        } else {
            WoodedBadlands
        }
    }

    fn pick_plateau_biome(&self, ti: usize, hi: usize, weirdness: P) -> Pays {
        if weirdness.1 >= 0 {
            if let Some(v) = PLATEAU_VARIANT[ti][hi] {
                return v;
            }
        }
        PLATEAU[ti][hi]
    }

    fn pick_peak_biome(&self, ti: usize, hi: usize, weirdness: P) -> Pays {
        if ti <= 2 {
            if weirdness.1 < 0 {
                JaggedPeaks
            } else {
                FrozenPeaks
            }
        } else if ti == 3 {
            StonyPeaks
        } else {
            self.pick_badlands_biome(hi, weirdness)
        }
    }

    fn pick_slope_biome(&self, ti: usize, hi: usize, weirdness: P) -> Pays {
        if ti >= 3 {
            self.pick_plateau_biome(ti, hi, weirdness)
        } else if hi <= 1 {
            SnowySlopes
        } else {
            Grove
        }
    }

    fn pick_shattered_biome(&self, ti: usize, hi: usize, weirdness: P) -> Pays {
        SHATTERED[ti][hi].unwrap_or_else(|| self.pick_middle_biome(ti, hi, weirdness))
    }

    fn add_off_coast_biomes(&mut self) {
        self.surface(FULL_RANGE, FULL_RANGE, MUSHROOM_FIELDS_CONTINENTALNESS, FULL_RANGE, FULL_RANGE, MushroomFields);
        for ti in 0..5 {
            let temperature = TEMPS[ti];
            self.surface(temperature, FULL_RANGE, DEEP_OCEAN_CONTINENTALNESS, FULL_RANGE, FULL_RANGE, OCEANS[0][ti]);
            self.surface(temperature, FULL_RANGE, OCEAN_CONTINENTALNESS, FULL_RANGE, FULL_RANGE, OCEANS[1][ti]);
    }
    }

    fn add_inland_biomes(&mut self) {
        self.add_mid_slice(span(-1.0, -0.93333334));
        self.add_high_slice(span(-0.93333334, -0.7666667));
        self.add_peaks(span(-0.7666667, -0.56666666));
        self.add_high_slice(span(-0.56666666, -0.4));
        self.add_mid_slice(span(-0.4, -0.26666668));
        self.add_low_slice(span(-0.26666668, -0.05));
        self.add_valleys(span(-0.05, 0.05));
        self.add_low_slice(span(0.05, 0.26666668));
        self.add_mid_slice(span(0.26666668, 0.4));
        self.add_high_slice(span(0.4, 0.56666666));
        self.add_peaks(span(0.56666666, 0.7666667));
        self.add_high_slice(span(0.7666667, 0.93333334));
        self.add_mid_slice(span(0.93333334, 1.0));
    }

    fn add_peaks(&mut self, weirdness: P) {
        for ti in 0..5 {
            let temperature = TEMPS[ti];
            for hi in 0..5 {
                let humidity = HUMIDS[hi];
                let middle_biome = self.pick_middle_biome(ti, hi, weirdness);
                let middle_biome_or_badlands_if_hot = self.pick_middle_biome_or_badlands_if_hot(ti, hi, weirdness);
                let middle_biome_or_badlands_if_hot_or_slope_if_cold = self.pick_middle_biome_or_badlands_if_hot_or_slope_if_cold(ti, hi, weirdness);
                let plateau_biome = self.pick_plateau_biome(ti, hi, weirdness);
                let shattered_biome = self.pick_shattered_biome(ti, hi, weirdness);
                let shattered_biome_or_windswept_savanna = self.maybe_pick_windswept_savanna_biome(ti, hi, weirdness, shattered_biome);
                let peak_biome = self.pick_peak_biome(ti, hi, weirdness);
                self.surface(temperature, humidity, join(COAST_CONTINENTALNESS, FAR_INLAND_CONTINENTALNESS), EROSIONS[0], weirdness, peak_biome);
                self.surface(temperature, humidity, join(COAST_CONTINENTALNESS, NEAR_INLAND_CONTINENTALNESS), EROSIONS[1], weirdness, middle_biome_or_badlands_if_hot_or_slope_if_cold);
                self.surface(temperature, humidity, join(MID_INLAND_CONTINENTALNESS, FAR_INLAND_CONTINENTALNESS), EROSIONS[1], weirdness, peak_biome);
                self.surface(temperature, humidity, join(COAST_CONTINENTALNESS, NEAR_INLAND_CONTINENTALNESS), join(EROSIONS[2], EROSIONS[3]), weirdness, middle_biome);
                self.surface(temperature, humidity, join(MID_INLAND_CONTINENTALNESS, FAR_INLAND_CONTINENTALNESS), EROSIONS[2], weirdness, plateau_biome);
                self.surface(temperature, humidity, MID_INLAND_CONTINENTALNESS, EROSIONS[3], weirdness, middle_biome_or_badlands_if_hot);
                self.surface(temperature, humidity, FAR_INLAND_CONTINENTALNESS, EROSIONS[3], weirdness, plateau_biome);
                self.surface(temperature, humidity, join(COAST_CONTINENTALNESS, FAR_INLAND_CONTINENTALNESS), EROSIONS[4], weirdness, middle_biome);
                self.surface(temperature, humidity, join(COAST_CONTINENTALNESS, NEAR_INLAND_CONTINENTALNESS), EROSIONS[5], weirdness, shattered_biome_or_windswept_savanna);
                self.surface(temperature, humidity, join(MID_INLAND_CONTINENTALNESS, FAR_INLAND_CONTINENTALNESS), EROSIONS[5], weirdness, shattered_biome);
                self.surface(temperature, humidity, join(COAST_CONTINENTALNESS, FAR_INLAND_CONTINENTALNESS), EROSIONS[6], weirdness, middle_biome);
            }
    }
    }

    fn add_high_slice(&mut self, weirdness: P) {
        for ti in 0..5 {
            let temperature = TEMPS[ti];
            for hi in 0..5 {
                let humidity = HUMIDS[hi];
                let middle_biome = self.pick_middle_biome(ti, hi, weirdness);
                let middle_biome_or_badlands_if_hot = self.pick_middle_biome_or_badlands_if_hot(ti, hi, weirdness);
                let middle_biome_or_badlands_if_hot_or_slope_if_cold = self.pick_middle_biome_or_badlands_if_hot_or_slope_if_cold(ti, hi, weirdness);
                let plateau_biome = self.pick_plateau_biome(ti, hi, weirdness);
                let shattered_biome = self.pick_shattered_biome(ti, hi, weirdness);
                let middle_biome_or_windswept_savanna = self.maybe_pick_windswept_savanna_biome(ti, hi, weirdness, middle_biome);
                let slope_biome = self.pick_slope_biome(ti, hi, weirdness);
                let peak_biome = self.pick_peak_biome(ti, hi, weirdness);
                self.surface(temperature, humidity, COAST_CONTINENTALNESS, join(EROSIONS[0], EROSIONS[1]), weirdness, middle_biome);
                self.surface(temperature, humidity, NEAR_INLAND_CONTINENTALNESS, EROSIONS[0], weirdness, slope_biome);
                self.surface(temperature, humidity, join(MID_INLAND_CONTINENTALNESS, FAR_INLAND_CONTINENTALNESS), EROSIONS[0], weirdness, peak_biome);
                self.surface(temperature, humidity, NEAR_INLAND_CONTINENTALNESS, EROSIONS[1], weirdness, middle_biome_or_badlands_if_hot_or_slope_if_cold);
                self.surface(temperature, humidity, join(MID_INLAND_CONTINENTALNESS, FAR_INLAND_CONTINENTALNESS), EROSIONS[1], weirdness, slope_biome);
                self.surface(temperature, humidity, join(COAST_CONTINENTALNESS, NEAR_INLAND_CONTINENTALNESS), join(EROSIONS[2], EROSIONS[3]), weirdness, middle_biome);
                self.surface(temperature, humidity, join(MID_INLAND_CONTINENTALNESS, FAR_INLAND_CONTINENTALNESS), EROSIONS[2], weirdness, plateau_biome);
                self.surface(temperature, humidity, MID_INLAND_CONTINENTALNESS, EROSIONS[3], weirdness, middle_biome_or_badlands_if_hot);
                self.surface(temperature, humidity, FAR_INLAND_CONTINENTALNESS, EROSIONS[3], weirdness, plateau_biome);
                self.surface(temperature, humidity, join(COAST_CONTINENTALNESS, FAR_INLAND_CONTINENTALNESS), EROSIONS[4], weirdness, middle_biome);
                self.surface(temperature, humidity, join(COAST_CONTINENTALNESS, NEAR_INLAND_CONTINENTALNESS), EROSIONS[5], weirdness, middle_biome_or_windswept_savanna);
                self.surface(temperature, humidity, join(MID_INLAND_CONTINENTALNESS, FAR_INLAND_CONTINENTALNESS), EROSIONS[5], weirdness, shattered_biome);
                self.surface(temperature, humidity, join(COAST_CONTINENTALNESS, FAR_INLAND_CONTINENTALNESS), EROSIONS[6], weirdness, middle_biome);
            }
    }
    }

    fn add_mid_slice(&mut self, weirdness: P) {
        self.surface(FULL_RANGE, FULL_RANGE, COAST_CONTINENTALNESS, join(EROSIONS[0], EROSIONS[2]), weirdness, StonyShore);
        self.surface(join(TEMPS[1], TEMPS[2]), FULL_RANGE, join(NEAR_INLAND_CONTINENTALNESS, FAR_INLAND_CONTINENTALNESS), EROSIONS[6], weirdness, Swamp);
        self.surface(join(TEMPS[3], TEMPS[4]), FULL_RANGE, join(NEAR_INLAND_CONTINENTALNESS, FAR_INLAND_CONTINENTALNESS), EROSIONS[6], weirdness, MangroveSwamp);
        for ti in 0..5 {
            let temperature = TEMPS[ti];
            for hi in 0..5 {
                let humidity = HUMIDS[hi];
                let middle_biome = self.pick_middle_biome(ti, hi, weirdness);
                let middle_biome_or_badlands_if_hot = self.pick_middle_biome_or_badlands_if_hot(ti, hi, weirdness);
                let middle_biome_or_badlands_if_hot_or_slope_if_cold = self.pick_middle_biome_or_badlands_if_hot_or_slope_if_cold(ti, hi, weirdness);
                let shattered_biome = self.pick_shattered_biome(ti, hi, weirdness);
                let plateau_biome = self.pick_plateau_biome(ti, hi, weirdness);
                let beach_biome = self.pick_beach_biome(ti, hi);
                let middle_biome_or_windswept_savanna = self.maybe_pick_windswept_savanna_biome(ti, hi, weirdness, middle_biome);
                let shattered_coast_biome = self.pick_shattered_coast_biome(ti, hi, weirdness);
                let slope_biome = self.pick_slope_biome(ti, hi, weirdness);
                self.surface(temperature, humidity, join(NEAR_INLAND_CONTINENTALNESS, FAR_INLAND_CONTINENTALNESS), EROSIONS[0], weirdness, slope_biome);
                self.surface(temperature, humidity, join(NEAR_INLAND_CONTINENTALNESS, MID_INLAND_CONTINENTALNESS), EROSIONS[1], weirdness, middle_biome_or_badlands_if_hot_or_slope_if_cold);
                self.surface(temperature, humidity, FAR_INLAND_CONTINENTALNESS, EROSIONS[1], weirdness, if ti == 0 { slope_biome } else { plateau_biome });
                self.surface(temperature, humidity, NEAR_INLAND_CONTINENTALNESS, EROSIONS[2], weirdness, middle_biome);
                self.surface(temperature, humidity, MID_INLAND_CONTINENTALNESS, EROSIONS[2], weirdness, middle_biome_or_badlands_if_hot);
                self.surface(temperature, humidity, FAR_INLAND_CONTINENTALNESS, EROSIONS[2], weirdness, plateau_biome);
                self.surface(temperature, humidity, join(COAST_CONTINENTALNESS, NEAR_INLAND_CONTINENTALNESS), EROSIONS[3], weirdness, middle_biome);
                self.surface(temperature, humidity, join(MID_INLAND_CONTINENTALNESS, FAR_INLAND_CONTINENTALNESS), EROSIONS[3], weirdness, middle_biome_or_badlands_if_hot);
                if weirdness.1 < 0 {
                    self.surface(temperature, humidity, COAST_CONTINENTALNESS, EROSIONS[4], weirdness, beach_biome);
                    self.surface(temperature, humidity, join(NEAR_INLAND_CONTINENTALNESS, FAR_INLAND_CONTINENTALNESS), EROSIONS[4], weirdness, middle_biome);
                } else {
                    self.surface(temperature, humidity, join(COAST_CONTINENTALNESS, FAR_INLAND_CONTINENTALNESS), EROSIONS[4], weirdness, middle_biome);
                }
                self.surface(temperature, humidity, COAST_CONTINENTALNESS, EROSIONS[5], weirdness, shattered_coast_biome);
                self.surface(temperature, humidity, NEAR_INLAND_CONTINENTALNESS, EROSIONS[5], weirdness, middle_biome_or_windswept_savanna);
                self.surface(temperature, humidity, join(MID_INLAND_CONTINENTALNESS, FAR_INLAND_CONTINENTALNESS), EROSIONS[5], weirdness, shattered_biome);
                if weirdness.1 < 0 {
                    self.surface(temperature, humidity, COAST_CONTINENTALNESS, EROSIONS[6], weirdness, beach_biome);
                } else {
                    self.surface(temperature, humidity, COAST_CONTINENTALNESS, EROSIONS[6], weirdness, middle_biome);
                }
                if ti == 0 {
                    self.surface(temperature, humidity, join(NEAR_INLAND_CONTINENTALNESS, FAR_INLAND_CONTINENTALNESS), EROSIONS[6], weirdness, middle_biome);
                }
            }
    }
    }

    fn add_low_slice(&mut self, weirdness: P) {
        self.surface(FULL_RANGE, FULL_RANGE, COAST_CONTINENTALNESS, join(EROSIONS[0], EROSIONS[2]), weirdness, StonyShore);
        self.surface(join(TEMPS[1], TEMPS[2]), FULL_RANGE, join(NEAR_INLAND_CONTINENTALNESS, FAR_INLAND_CONTINENTALNESS), EROSIONS[6], weirdness, Swamp);
        self.surface(join(TEMPS[3], TEMPS[4]), FULL_RANGE, join(NEAR_INLAND_CONTINENTALNESS, FAR_INLAND_CONTINENTALNESS), EROSIONS[6], weirdness, MangroveSwamp);
        for ti in 0..5 {
            let temperature = TEMPS[ti];
            for hi in 0..5 {
                let humidity = HUMIDS[hi];
                let middle_biome = self.pick_middle_biome(ti, hi, weirdness);
                let middle_biome_or_badlands_if_hot = self.pick_middle_biome_or_badlands_if_hot(ti, hi, weirdness);
                let middle_biome_or_badlands_if_hot_or_slope_if_cold = self.pick_middle_biome_or_badlands_if_hot_or_slope_if_cold(ti, hi, weirdness);
                let beach_biome = self.pick_beach_biome(ti, hi);
                let middle_biome_or_windswept_savanna = self.maybe_pick_windswept_savanna_biome(ti, hi, weirdness, middle_biome);
                let shattered_coast_biome = self.pick_shattered_coast_biome(ti, hi, weirdness);
                self.surface(temperature, humidity, NEAR_INLAND_CONTINENTALNESS, join(EROSIONS[0], EROSIONS[1]), weirdness, middle_biome_or_badlands_if_hot);
                self.surface(temperature, humidity, join(MID_INLAND_CONTINENTALNESS, FAR_INLAND_CONTINENTALNESS), join(EROSIONS[0], EROSIONS[1]), weirdness, middle_biome_or_badlands_if_hot_or_slope_if_cold);
                self.surface(temperature, humidity, NEAR_INLAND_CONTINENTALNESS, join(EROSIONS[2], EROSIONS[3]), weirdness, middle_biome);
                self.surface(temperature, humidity, join(MID_INLAND_CONTINENTALNESS, FAR_INLAND_CONTINENTALNESS), join(EROSIONS[2], EROSIONS[3]), weirdness, middle_biome_or_badlands_if_hot);
                self.surface(temperature, humidity, COAST_CONTINENTALNESS, join(EROSIONS[3], EROSIONS[4]), weirdness, beach_biome);
                self.surface(temperature, humidity, join(NEAR_INLAND_CONTINENTALNESS, FAR_INLAND_CONTINENTALNESS), EROSIONS[4], weirdness, middle_biome);
                self.surface(temperature, humidity, COAST_CONTINENTALNESS, EROSIONS[5], weirdness, shattered_coast_biome);
                self.surface(temperature, humidity, NEAR_INLAND_CONTINENTALNESS, EROSIONS[5], weirdness, middle_biome_or_windswept_savanna);
                self.surface(temperature, humidity, join(MID_INLAND_CONTINENTALNESS, FAR_INLAND_CONTINENTALNESS), EROSIONS[5], weirdness, middle_biome);
                self.surface(temperature, humidity, COAST_CONTINENTALNESS, EROSIONS[6], weirdness, beach_biome);
                if ti == 0 {
                    self.surface(temperature, humidity, join(NEAR_INLAND_CONTINENTALNESS, FAR_INLAND_CONTINENTALNESS), EROSIONS[6], weirdness, middle_biome);
                }
            }
    }
    }

    fn add_valleys(&mut self, weirdness: P) {
        self.surface(FROZEN_RANGE, FULL_RANGE, COAST_CONTINENTALNESS, join(EROSIONS[0], EROSIONS[1]), weirdness, if weirdness.1 < 0 { StonyShore } else { FrozenRiver });
        self.surface(UNFROZEN_RANGE, FULL_RANGE, COAST_CONTINENTALNESS, join(EROSIONS[0], EROSIONS[1]), weirdness, if weirdness.1 < 0 { StonyShore } else { River });
        self.surface(FROZEN_RANGE, FULL_RANGE, NEAR_INLAND_CONTINENTALNESS, join(EROSIONS[0], EROSIONS[1]), weirdness, FrozenRiver);
        self.surface(UNFROZEN_RANGE, FULL_RANGE, NEAR_INLAND_CONTINENTALNESS, join(EROSIONS[0], EROSIONS[1]), weirdness, River);
        self.surface(FROZEN_RANGE, FULL_RANGE, join(COAST_CONTINENTALNESS, FAR_INLAND_CONTINENTALNESS), join(EROSIONS[2], EROSIONS[5]), weirdness, FrozenRiver);
        self.surface(UNFROZEN_RANGE, FULL_RANGE, join(COAST_CONTINENTALNESS, FAR_INLAND_CONTINENTALNESS), join(EROSIONS[2], EROSIONS[5]), weirdness, River);
        self.surface(FROZEN_RANGE, FULL_RANGE, COAST_CONTINENTALNESS, EROSIONS[6], weirdness, FrozenRiver);
        self.surface(UNFROZEN_RANGE, FULL_RANGE, COAST_CONTINENTALNESS, EROSIONS[6], weirdness, River);
        self.surface(join(TEMPS[1], TEMPS[2]), FULL_RANGE, join(INLAND_CONTINENTALNESS, FAR_INLAND_CONTINENTALNESS), EROSIONS[6], weirdness, Swamp);
        self.surface(join(TEMPS[3], TEMPS[4]), FULL_RANGE, join(INLAND_CONTINENTALNESS, FAR_INLAND_CONTINENTALNESS), EROSIONS[6], weirdness, MangroveSwamp);
        self.surface(FROZEN_RANGE, FULL_RANGE, join(INLAND_CONTINENTALNESS, FAR_INLAND_CONTINENTALNESS), EROSIONS[6], weirdness, FrozenRiver);
        for ti in 0..5 {
            let temperature = TEMPS[ti];
            for hi in 0..5 {
                let humidity = HUMIDS[hi];
                let middle_biome_or_badlands_if_hot = self.pick_middle_biome_or_badlands_if_hot(ti, hi, weirdness);
                self.surface(temperature, humidity, join(MID_INLAND_CONTINENTALNESS, FAR_INLAND_CONTINENTALNESS), join(EROSIONS[0], EROSIONS[1]), weirdness, middle_biome_or_badlands_if_hot);
            }
    }
    }
}

/// Toutes les boites de la surface, dans l'ordre de Minecraft (addOffCoastBiomes puis addInlandBiomes).
fn boxes() -> Vec<([P; 7], Pays)> {
    let mut b = Builder { out: Vec::new() };
    b.add_off_coast_biomes();
    b.add_inland_biomes();
    b.out
}

/// Un noeud de l'arbre R : une feuille (le rang de sa boite) ou un sous-arbre, et la boite qui les contient.
enum Node {
    Leaf(usize),
    Sub([P; 7], Vec<Node>),
}

struct Tree {
    leaves: Vec<([P; 7], Pays)>,
    root: Node,
}

/// L'ecart d'une valeur a une plage (Parameter.distance).
fn gap(p: P, v: i64) -> i64 {
    let l = v - p.1;
    let m = p.0 - v;
    if l > 0 {
        l
    } else {
        m.max(0)
    }
}

/// Le carre de la distance d'un point a une boite.
fn distance(space: &[P; 7], target: &[i64; 7]) -> i64 {
    (0..7).map(|i| gap(space[i], target[i]).pow(2)).sum()
}

const CHILDREN_PER_NODE: usize = 19;

impl Tree {
    fn space(&self, n: &Node) -> [P; 7] {
        match n {
            Node::Leaf(i) => self.leaves[*i].0,
            Node::Sub(s, _) => *s,
        }
    }

    /// La boite qui contient toutes celles-ci (buildParameterSpace).
    fn bounds(&self, children: &[Node]) -> [P; 7] {
        let mut b = self.space(&children[0]);
        for c in &children[1..] {
            let s = self.space(c);
            for d in 0..7 {
                b[d] = (b[d].0.min(s[d].0), b[d].1.max(s[d].1));
            }
        }
        b
    }

    /// La cle de tri d'une boite : le centre de chaque plage, a partir de la dimension `dim` (sort, comparator).
    fn key(s: &[P; 7], dim: usize, absolute: bool) -> [i64; 7] {
        std::array::from_fn(|k| {
            let p = s[(dim + k) % 7];
            let c = (p.0 + p.1) / 2;
            if absolute {
                c.abs()
            } else {
                c
            }
        })
    }

    /// Batit un noeud sur ces enfants (RTree.build) : dix-neuf au plus sous un meme noeud, ranges par l'ampleur de
    /// leur centre ; au-dela, des paquets de puissances de dix-neuf, coupes selon la dimension ou ils coutent le moins.
    fn build(&self, mut children: Vec<Node>) -> Node {
        if children.len() == 1 {
            return children.pop().unwrap();
        }
        if children.len() <= CHILDREN_PER_NODE {
            children.sort_by_key(|n| self.space(n).iter().map(|p| ((p.0 + p.1) / 2).abs()).sum::<i64>());
            let b = self.bounds(&children);
            return Node::Sub(b, children);
        }
        let spaces: Vec<[P; 7]> = children.iter().map(|n| self.space(n)).collect();
        let expected = (CHILDREN_PER_NODE as f64).powf(((children.len() as f64 - 0.01).ln() / (CHILDREN_PER_NODE as f64).ln()).floor()) as usize;
        // Les enfants se trient l'un apres l'autre selon chaque dimension, comme dans Minecraft (le tri garde l'ordre
        // des egaux).
        let mut perm: Vec<usize> = (0..children.len()).collect();
        let mut best: Option<(i64, Vec<usize>, usize)> = None;
        for d in 0..7 {
            perm.sort_by_key(|&i| Self::key(&spaces[i], d, false));
            let cost: i64 = perm
                .chunks(expected)
                .map(|ch| {
                    (0..7)
                        .map(|k| {
                            let lo = ch.iter().map(|&i| spaces[i][k].0).min().unwrap();
                            let hi = ch.iter().map(|&i| spaces[i][k].1).max().unwrap();
                            (hi - lo).abs()
                        })
                        .sum::<i64>()
                })
                .sum();
            if best.as_ref().is_none_or(|(m, _, _)| *m > cost) {
                best = Some((cost, perm.clone(), d));
            }
        }
        let (_, order, dim) = best.unwrap();
        let mut slots: Vec<Option<Node>> = children.into_iter().map(Some).collect();
        let mut buckets: Vec<([P; 7], Vec<Node>)> = order
            .chunks(expected)
            .map(|ch| {
                let nodes: Vec<Node> = ch.iter().map(|&i| slots[i].take().unwrap()).collect();
                (self.bounds(&nodes), nodes)
            })
            .collect();
        buckets.sort_by_key(|(s, _)| Self::key(s, dim, true));
        let subs: Vec<Node> = buckets.into_iter().map(|(_, c)| self.build(c)).collect();
        let b = self.bounds(&subs);
        Node::Sub(b, subs)
    }

    /// La feuille la plus proche (SubTree.search), a partir d'une candidate.
    fn search(&self, n: &Node, target: &[i64; 7], candidate: Option<usize>) -> Option<usize> {
        let Node::Sub(_, children) = n else {
            let Node::Leaf(i) = n else { unreachable!() };
            return Some(*i);
        };
        let mut min = candidate.map_or(i64::MAX, |c| distance(&self.leaves[c].0, target));
        let mut closest = candidate;
        for child in children {
            let d = distance(&self.space(child), target);
            if min > d {
                let leaf = self.search(child, target, closest).unwrap();
                let ld = if matches!(child, Node::Leaf(i) if *i == leaf) { d } else { distance(&self.leaves[leaf].0, target) };
                if min > ld {
                    min = ld;
                    closest = Some(leaf);
                }
            }
        }
        closest
    }
}

fn tree() -> &'static Tree {
    static TREE: std::sync::OnceLock<Tree> = std::sync::OnceLock::new();
    TREE.get_or_init(|| {
        let leaves = boxes();
        let mut t = Tree { leaves, root: Node::Leaf(0) };
        let nodes: Vec<Node> = (0..t.leaves.len()).map(Node::Leaf).collect();
        t.root = t.build(nodes);
        t
    })
}

/// Le pays de la surface au climat (continentalite, erosion, bizarrerie, temperature, humidite), a la profondeur 0.
pub fn pick(c: f32, e: f32, w: f32, t: f32, h: f32) -> Pays {
    let tr = tree();
    let target = [q(t), q(h), q(c), q(e), 0, q(w), 0];
    let leaf = tr.search(&tr.root, &target, None).unwrap();
    tr.leaves[leaf].1
}

#[cfg(test)]
mod tests {
    use super::*;

    /// G88 : l'arbre R trouve toujours une boite a la distance la plus courte (comme la recherche exhaustive de
    /// Minecraft, findValueBruteForce) ; les champignons, les fosses, les mers, les fleuves, les pics et les plateaux
    /// tombent ou les tables de Minecraft les mettent ; et hors des recouvrements des boites, le plus proche voisin
    /// rend le pays que la lecture par cases donnait.
    #[test]
    fn the_biomes_are_the_nearest_like_minecraft() {
        let tr = tree();
        assert_eq!(tr.leaves.len() % 2, 0);
        let mut rng = crate::util::Rng::new(88);
        let mut same = 0;
        let n = 4000;
        for _ in 0..n {
            let v = |rng: &mut crate::util::Rng, a: f32, b: f32| a + rng.f() * (b - a);
            let (c, e, w, t, h) = (v(&mut rng, -1.2, 1.2), v(&mut rng, -1.0, 1.0), v(&mut rng, -1.0, 1.0), v(&mut rng, -1.0, 1.0), v(&mut rng, -1.0, 1.0));
            let target = [q(t), q(h), q(c), q(e), 0, q(w), 0];
            let leaf = tr.search(&tr.root, &target, None).unwrap();
            let best = tr.leaves.iter().map(|(s, _)| distance(s, &target)).min().unwrap();
            assert_eq!(distance(&tr.leaves[leaf].0, &target), best, "{c} {e} {w} {t} {h}");
            if pick(c, e, w, t, h) == crate::pays::pick(c, e, w, t, h) {
                same += 1;
            }
        }
        println!("{same} sur {n}");
        assert!(same * 100 >= n * 97, "{same} sur {n}");
        assert_eq!(pick(-1.15, 0.0, 0.3, 0.0, 0.0), MushroomFields);
        assert_eq!(pick(-0.8, 0.0, 0.3, -0.8, 0.0), DeepFrozenOcean);
        assert_eq!(pick(-0.3, 0.0, 0.3, 0.7, 0.0), WarmOcean);
        assert_eq!(pick(0.2, 0.0, 0.0, 0.0, 0.0), River);
        assert_eq!(pick(0.5, -0.9, 0.6, -0.8, 0.0), FrozenPeaks);
        assert_eq!(pick(0.5, -0.9, -0.6, -0.8, 0.0), JaggedPeaks);
        assert_eq!(pick(0.5, -0.9, 0.6, 0.4, 0.0), StonyPeaks);
        assert_eq!(pick(0.5, -0.3, 0.3, 0.0, 0.5), PaleGarden);
        assert_eq!(pick(0.1, 0.3, -0.1, 0.0, -0.5), FlowerForest);
    }
}
