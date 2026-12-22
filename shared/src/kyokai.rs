//! Le kyokai, la bordure reglable du monde (le WorldBorder de Minecraft 26.3, en nos propres mots) : un carre centre
//! ou l'on veut, de 1 bloc a 59 999 968 de cote, qui peut grandir ou retrecir en un temps donne. On ne le franchit
//! pas ; on n'y pose ni n'y casse rien au-dela ; qui s'y trouve dehors, plus loin que la marge (5 blocs), perd
//! 0,2 point par bloc de trop (au moins 1). L'alerte : a 5 blocs du mur, ou quand le mur qui se resserre l'atteindra
//! dans moins de 15 secondes. Le mur est un voile de shimenawa : bleu au repos, rouge s'il se resserre, vert s'il
//! s'elargit.

/// La plus grande taille (deux fois 29 999 984).
pub const MAX: f64 = 59_999_968.0;

#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Border {
    pub center: [f64; 2],
    /// La taille de depart et d'arrivee du mouvement en cours, et ce qu'il en reste (ms) sur sa duree.
    pub from: f64,
    pub to: f64,
    pub left_ms: i64,
    pub total_ms: i64,
    /// Les points perdus par bloc au-dela de la marge.
    pub damage: f64,
    pub buffer: f64,
    pub warn_dist: i32,
    pub warn_time: i32,
}

impl Default for Border {
    fn default() -> Self {
        Border { center: [0.0, 0.0], from: MAX, to: MAX, left_ms: 0, total_ms: 0, damage: 0.2, buffer: 5.0, warn_dist: 5, warn_time: 15 }
    }
}

impl Border {
    /// Celle d'un monde sans bord (la Terre a 1:1) : tout est dedans.
    pub fn sans() -> Border {
        Border { from: f64::INFINITY, to: f64::INFINITY, ..Border::default() }
    }

    /// La taille du moment (lineaire entre le depart et l'arrivee).
    pub fn size(&self) -> f64 {
        if self.left_ms <= 0 || self.total_ms <= 0 {
            return self.to;
        }
        let k = 1.0 - self.left_ms as f64 / self.total_ms as f64;
        self.from + (self.to - self.from) * k
    }

    /// Avance le mouvement de `ms` millisecondes.
    pub fn tick(&mut self, ms: i64) {
        if self.left_ms > 0 {
            self.left_ms = (self.left_ms - ms).max(0);
        }
    }

    /// Change de taille, d'un coup (`ms` = 0) ou en `ms` millisecondes.
    pub fn resize(&mut self, to: f64, ms: i64) {
        let to = to.clamp(1.0, MAX);
        self.from = self.size();
        self.to = to;
        self.left_ms = ms.max(0);
        self.total_ms = ms.max(0);
    }

    /// Les bords : (ouest, nord, est, sud), sans sortir du monde.
    pub fn bounds(&self) -> [f64; 4] {
        let h = self.size() / 2.0;
        let lim = if self.to.is_infinite() { f64::INFINITY } else { crate::WORLD_BORDER };
        [(self.center[0] - h).max(-lim), (self.center[1] - h).max(-lim), (self.center[0] + h).min(lim), (self.center[1] + h).min(lim)]
    }

    /// La distance au mur le plus proche : positive dedans, negative dehors.
    pub fn distance(&self, x: f64, z: f64) -> f64 {
        let b = self.bounds();
        (x - b[0]).min(z - b[1]).min(b[2] - x).min(b[3] - z)
    }

    /// Le bloc est-il dedans (on peut y poser, y casser) ?
    pub fn holds(&self, p: [i32; 3]) -> bool {
        let b = self.bounds();
        (p[0] as f64 + 1.0) > b[0] && (p[0] as f64) < b[2] && (p[2] as f64 + 1.0) > b[1] && (p[2] as f64) < b[3]
    }

    /// Ramene un point dans le carre (a un rayon `r` du mur).
    pub fn clamp(&self, x: f64, z: f64, r: f64) -> (f64, f64) {
        let b = self.bounds();
        let cl = |v: f64, lo: f64, hi: f64| if lo + r > hi - r { (lo + hi) / 2.0 } else { v.clamp(lo + r, hi - r) };
        (cl(x, b[0], b[2]), cl(z, b[1], b[3]))
    }

    /// Les degats d'un coup du mur, en `(x, z)` : 0 dedans ou dans la marge.
    pub fn hurt(&self, x: f64, z: f64) -> f32 {
        let d = self.distance(x, z) + self.buffer;
        if d >= 0.0 || self.damage <= 0.0 {
            return 0.0;
        }
        ((-d * self.damage).floor() as f32).max(1.0)
    }

    /// Le mur se resserre (-1), s'elargit (1), ou reste (0).
    pub fn moving(&self) -> i8 {
        if self.left_ms <= 0 || self.from == self.to {
            0
        } else if self.to < self.from {
            -1
        } else {
            1
        }
    }

    /// L'alerte du moment, de 0 a 1, en `(x, z)` : la distance d'alerte, ou le temps qui reste au mur qui se resserre
    /// pour arriver la.
    pub fn warning(&self, x: f64, z: f64) -> f32 {
        let d = self.distance(x, z);
        let mut warn = self.warn_dist as f64;
        if self.moving() < 0 && self.total_ms > 0 {
            // La vitesse du mur (blocs par seconde, pour un bord), et ce qu'il couvre pendant le temps d'alerte.
            let speed = (self.from - self.to).abs() / 2.0 / (self.total_ms as f64 / 1000.0);
            warn = warn.max(speed * self.warn_time as f64);
        }
        if warn <= 0.0 || d >= warn {
            0.0
        } else {
            (1.0 - d.max(0.0) / warn) as f32
        }
    }

    /// La bordure du monde ordinaire, ou aucune ?
    pub fn untouched(&self) -> bool {
        *self == Border::default() || *self == Border::sans()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// E10 : le kyokai se resserre, garde, blesse au-dela de la marge et alerte.
    #[test]
    fn the_border_shrinks_and_hurts() {
        let mut b = Border::default();
        assert!(b.untouched() && b.holds([29_999_000, 64, 0]) && !b.holds([30_000_000, 64, 0]));
        let s = Border::sans();
        assert!(s.untouched() && s.holds([97_716_277, 2873, 1_155_796]) && s.hurt(9.7e7, 1.1e6) == 0.0);
        assert_eq!(s.clamp(9.7e7, -5.0, 0.3), (9.7e7, -5.0));
        b.resize(100.0, 0);
        assert_eq!(b.bounds(), [-50.0, -50.0, 50.0, 50.0]);
        assert!(b.holds([49, 70, -50]) && !b.holds([50, 70, 0]));
        assert_eq!(b.hurt(54.0, 0.0), 0.0, "dans la marge");
        assert_eq!(b.hurt(60.0, 0.0), 1.0, "au moins 1");
        assert_eq!(b.hurt(105.0, 0.0), 10.0);
        assert_eq!(b.clamp(80.0, -3.0, 0.3), (49.7, -3.0));
        // De 100 a 20 en 10 s : 40 a 5 s, et l'alerte porte a 15 s du mur (4 blocs par seconde, 60 blocs).
        b.resize(20.0, 10_000);
        b.tick(5_000);
        assert_eq!((b.size(), b.moving()), (60.0, -1));
        assert!(b.warning(0.0, 0.0) > 0.0);
        b.tick(6_000);
        assert_eq!((b.size(), b.moving()), (20.0, 0));
        assert_eq!(b.warning(0.0, 0.0), 0.0);
        assert!(b.warning(7.0, 0.0) > 0.0);
        b.center = [1000.0, 0.0];
        assert!(b.distance(0.0, 0.0) < -900.0);
    }
}
