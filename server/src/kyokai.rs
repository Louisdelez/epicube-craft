//! Le kyokai cote serveur (les regles dans `shared::kyokai`) : la commande /bordure, sa sauvegarde
//! (`bordure.txt`), le mouvement du mur, les degats au-dela de la marge, le mur qu'on ne franchit pas. Le Yomi en
//! a une huit fois plus petite (son echelle) ; Takamagahara, la meme.
use super::*;
use shared::kyokai::Border;

/// La bordure notee dans la sauvegarde, sinon celle du monde ordinaire.
pub(crate) fn load(dir: &Option<PathBuf>) -> Border {
    let Some(t) = dir.as_ref().and_then(|d| std::fs::read_to_string(d.join("bordure.txt")).ok()) else { return Border::default() };
    let v: Vec<f64> = t.split_whitespace().filter_map(|w| w.parse().ok()).collect();
    if v.len() < 10 {
        return Border::default();
    }
    Border { center: [v[0], v[1]], from: v[2], to: v[3], left_ms: v[4] as i64, total_ms: v[5] as i64, damage: v[6], buffer: v[7], warn_dist: v[8] as i32, warn_time: v[9] as i32 }
}

impl Server {
    /// La bordure dans une dimension.
    pub(crate) fn border_in(&self, dim: shared::terre::Terre) -> Border {
        // La Terre est ronde : elle n'a pas de bord, et la bordure n'y va pas.
        if shared::terre::globe(dim) {
            return Border::default();
        }
        let mut b = self.border;
        let k = shared::terre::echelle(dim) as f64;
        if k != 1.0 && !b.untouched() {
            b.center = [b.center[0] / k, b.center[1] / k];
            (b.from, b.to) = ((b.from / k).max(1.0), (b.to / k).max(1.0));
        }
        b
    }

    /// La bordure a change : on la note et on la dit a chacun, a l'echelle de sa dimension.
    pub(crate) fn border_changed(&mut self) {
        if let Some(dir) = &self.save_dir {
            let b = &self.border;
            let text = format!("{} {} {} {} {} {} {} {} {} {}\n", b.center[0], b.center[1], b.from, b.to, b.left_ms, b.total_ms, b.damage, b.buffer, b.warn_dist, b.warn_time);
            let _ = disque::ecrire(&dir.join("bordure.txt"), text.as_bytes());
        }
        let ids: Vec<u32> = self.clients.keys().copied().collect();
        for id in ids {
            self.send_border(id);
        }
    }

    pub(crate) fn send_border(&self, id: u32) {
        if let Some(c) = self.clients.get(&id) {
            if !self.border.untouched() {
                c.send(ServerMsg::Border { b: self.border_in(c.dim) });
            }
        }
    }

    /// A chaque tick : le mur avance ; a la fin de son mouvement, on le note.
    pub(crate) fn border_tick(&mut self) {
        if self.border.left_ms > 0 {
            self.border.tick((DT * 1000.0) as i64);
            if self.border.left_ms == 0 || self.tick % (TPS as u64 * 10) == 0 {
                self.border_changed();
            }
        }
    }

    /// Le mur qu'on ne franchit pas : qui etait dedans et passerait dehors est ramene contre lui.
    pub(crate) fn border_blocks(&self, dim: shared::terre::Terre, from: [f64; 3], to: [f64; 3]) -> Option<[f64; 3]> {
        if self.border.untouched() || shared::terre::globe(dim) {
            return None;
        }
        let b = self.border_in(dim);
        if b.distance(from[0], from[2]) >= 0.0 && b.distance(to[0], to[2]) < 0.3 {
            let (x, z) = b.clamp(to[0], to[2], 0.3);
            return Some([x, to[1], z]);
        }
        None
    }

    /// /bordure : voir, fixer, ajouter [duree : des ticks, ou 10s, 1d, G12], centre <x> <z>, degats <n>, marge <n>, alerte distance|temps <n>.
    pub(crate) fn cmd_border(&mut self, args: &[&str]) -> Result<String, String> {
        let num = |w: Option<&&str>, what: &str| -> Result<f64, String> {
            let w = w.ok_or_else(|| format!("Il manque {what}"))?;
            w.parse::<f64>().ok().filter(|v| v.is_finite()).ok_or_else(|| format!("Nombre invalide : {w}"))
        };
        let secs = |w: Option<&&str>| -> Result<i64, String> {
            match w {
                None => Ok(0),
                Some(w) => shared::selecteur::ticks(w).filter(|t| (0..=2_000_000_000).contains(t)).map(|t| t * 50).ok_or_else(|| format!("Durée invalide : {w} (des ticks, ou 10s, 1d)")),
            }
        };
        let fmt = |v: f64| format!("{:.1}", v).trim_end_matches(".0").to_string();
        let out = match args.first().copied().unwrap_or("voir") {
            "voir" | "get" => return Ok(format!("La bordure mesure {} blocs de côté", fmt(self.border.size()))),
            w @ ("fixer" | "set" | "ajouter" | "add") => {
                let v = num(args.get(1), "la taille")?;
                let to = if matches!(w, "ajouter" | "add") { self.border.size() + v } else { v };
                if !(1.0..=shared::kyokai::MAX).contains(&to) {
                    return Err(format!("La bordure va de 1 à {} blocs", fmt(shared::kyokai::MAX)));
                }
                let ms = secs(args.get(2))?;
                let was = self.border.size();
                self.border.resize(to, ms);
                if ms == 0 {
                    format!("La bordure mesure maintenant {} blocs de côté", fmt(to))
                } else if to < was {
                    format!("La bordure se resserre à {} blocs en {} secondes", fmt(to), fmt(ms as f64 / 1000.0))
                } else {
                    format!("La bordure s'élargit à {} blocs en {} secondes", fmt(to), fmt(ms as f64 / 1000.0))
                }
            }
            "centre" | "center" => {
                let (x, z) = (num(args.get(1), "x")?, num(args.get(2), "z")?);
                if x.abs() > shared::WORLD_BORDER || z.abs() > shared::WORLD_BORDER {
                    return Err("Le centre doit rester dans le monde".into());
                }
                self.border.center = [x, z];
                format!("Le centre de la bordure est en {}, {}", fmt(x), fmt(z))
            }
            "degats" | "damage" => {
                let (what, v) = match args.get(1).copied() {
                    Some("marge" | "buffer") => ("marge", num(args.get(2), "la marge")?),
                    Some("quantite" | "amount") => ("degats", num(args.get(2), "les dégâts")?),
                    _ => ("degats", num(args.get(1), "les dégâts")?),
                };
                if v < 0.0 {
                    return Err("Il faut un nombre positif".into());
                }
                if what == "marge" {
                    self.border.buffer = v;
                    format!("La marge de la bordure est de {} blocs", fmt(v))
                } else {
                    self.border.damage = v;
                    format!("La bordure blesse de {} par bloc", fmt(v))
                }
            }
            "marge" | "buffer" => {
                let v = num(args.get(1), "la marge")?.max(0.0);
                self.border.buffer = v;
                format!("La marge de la bordure est de {} blocs", fmt(v))
            }
            "alerte" | "warning" => {
                let v = num(args.get(2), "la valeur")?.clamp(0.0, i32::MAX as f64) as i32;
                match args.get(1).copied() {
                    Some("distance") => {
                        self.border.warn_dist = v;
                        format!("L'alerte de la bordure sonne à {v} blocs")
                    }
                    Some("temps" | "time") => {
                        self.border.warn_time = v;
                        format!("L'alerte de la bordure sonne {v} secondes avant le mur")
                    }
                    _ => return Err("/bordure alerte distance|temps <n>".into()),
                }
            }
            w => return Err(format!("Inconnu : {w}. /bordure voir|fixer|ajouter|centre|degats|marge|alerte")),
        };
        self.border_changed();
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// E10 : /bordure fixe le carre ; on ne le franchit pas ; dehors, au-dela de la marge, on est blesse ; on n'y
    /// pose rien au-dela ; le Yomi a la sienne huit fois plus petite.
    #[test]
    fn the_border_command_and_its_wall() {
        let mut srv = Server::new(7, None);
        assert!(srv.cmd_border(&["fixer", "40"]).unwrap().contains("40"));
        assert_eq!(srv.border.bounds(), [-20.0, -20.0, 20.0, 20.0]);
        assert_eq!(srv.border_blocks(0, [19.0, 100.0, 0.0], [21.0, 100.0, 0.0]), Some([19.7, 100.0, 0.0]));
        assert_eq!(srv.border_blocks(0, [30.0, 100.0, 0.0], [31.0, 100.0, 0.0]), None, "dehors, on va ou l'on veut");
        assert_eq!(srv.border_in(1).bounds(), [-2.5, -2.5, 2.5, 2.5]);
        srv.cmd_border(&["ajouter", "-20", "200"]).unwrap();
        for _ in 0..100 {
            srv.border_tick();
        }
        assert!((srv.border.size() - 30.0).abs() < 0.2, "{}", srv.border.size());
        srv.cmd_border(&["centre", "100", "0"]).unwrap();
        assert!(!srv.border.holds([0, 70, 0]));
        assert!(srv.cmd_border(&["fixer", "0"]).is_err());
        assert!(srv.cmd_border(&["ajouter", "10", "10s"]).unwrap().contains("10 secondes"), "200 ticks, ou 10s");
        assert!(load(&None).untouched());
    }
}
