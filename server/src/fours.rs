//! Les fours et les machines qui font une chose d'une autre, en temps du monde (`shared::temps`).
//!
//! - Une fournee cuit ensemble, dans le temps d'un seul objet ; ce qu'on y ajoute la refroidit d'autant.
//! - Le feu brule ce que ses kilos donnent ; quand il n'y a plus rien a cuire, on le couvre, et ce qui reste attend la fournee
//!   suivante. Un four qui s'eteint en route refroidit deux fois plus vite qu'il ne chauffait.
//! - Ce qu'on fait a la manivelle va a l'heure du joueur (`machines::a_la_main`) ; ce qui a besoin d'un bras ou d'un moteur ne
//!   travaille pas quand personne n'est la. Tout le reste rattrape l'absence.
use super::*;
use shared::blocks::B;
use shared::usa::machines as ma;

/// Une journee et sa nuit au sechoir, sous un ciel ordinaire : ce qu'il en reste de bonnes heures.
const SECHOIR_MOYEN: f64 = 0.6;

impl Server {
    /// Une chose cliquee dans la liste de ce qu'une machine transforme : ce que porte sa case d'entree, si c'est autre chose, retourne a
    /// l'inventaire ; puis un objet de plus y passe (Maj : jusqu'a la pile pleine).
    pub(crate) fn fill_furnace(&mut self, id: u32, input: shared::items::Id, all: bool) {
        let Some(c) = self.clients.get_mut(&id) else { return };
        let Win::Furnace(p) = c.window else { return };
        let kind = self.world.bloc_de(p);
        if c.dead || shared::ro::donne(kind, input).is_none() {
            return;
        }
        let Some(f) = self.world.furnaces.get_mut(&p) else { return };
        if let Some(old) = f.input.filter(|s| s.id != input) {
            let mut inv = c.inv;
            if add_to(&mut inv, old).is_some() {
                return;
            }
            c.inv = inv;
            f.input = None;
        }
        let have = f.input.map_or(0, |s| s.n);
        let room = shared::items::max_stack(input).saturating_sub(have);
        let mut want = if all { room } else { room.min(1) };
        for slot in c.inv.iter_mut() {
            let Some(st) = slot.as_mut().filter(|s| want > 0 && s.id == input && f.input.is_none_or(|i| shared::items::same(&i, s))) else { continue };
            let moved = st.n.min(want);
            f.input = Some(shared::items::Stack { n: f.input.map_or(0, |i| i.n) + moved, ..*st });
            st.n -= moved;
            want -= moved;
            if st.n == 0 {
                *slot = None;
            }
        }
        c.inv_dirty = true;
        self.cont_dirty.insert(p);
    }

    /// Ce que cette machine met d'ardeur : la manivelle qu'on tient ou le courant de son moteur ; le soleil d'un sechoir.
    fn effort_de(&self, p: [i32; 3], b: B, pas: f64, bras: &HashSet<[i32; 3]>) -> f64 {
        if !shared::apport::machine_de(b) || !ma::sans_feu(b) || b == shared::apport::PRESSE_FROMAGE {
            // (La presse a fromage serre toute seule, sous son poids.)
            return 1.0;
        }
        if ma::a_bras(b) {
            return (self.world.science.watts(p) * ma::MOTEUR / ma::BRAS).min(8.0).max(bras.contains(&p) as u8 as f64);
        }
        if pas > 6.0 * shared::temps::HEURE {
            return SECHOIR_MOYEN;
        }
        match self.precip_at([p[0], p[1] + 1, p[2]]) {
            meteo::Precip::None if self.is_day() => 1.0,
            meteo::Precip::None => 0.5,
            _ => 0.0,
        }
    }

    pub(crate) fn tick_furnaces(&mut self) {
        if self.world.furnaces.is_empty() {
            return;
        }
        // Un kamado, un gril d'avant qui brulaient encore par magie : ils deviennent de vrais fours, et rendent ce qu'ils tenaient.
        let vieux: Vec<([i32; 3], (B, u8))> = self.world.furnaces.keys().filter_map(|p| Some((*p, self.world.get(*p)?))).filter(|x| matches!(x.1 .0, shared::blocks::FURNACE | shared::blocks::SMOKER)).collect();
        for (p, (b, m)) in vieux {
            self.refaire_four(p, b, m);
        }
        let vus: Vec<([i32; 3], B)> = self.world.furnaces.keys().filter_map(|p| Some((*p, self.world.get(*p)?.0))).collect();
        let bras: HashSet<[i32; 3]> = self.clients.values().filter(|c| c.ready && !c.dead && c.dim == self.dim).filter_map(|c| if let Win::Furnace(p) = c.window { Some(p) } else { None }).collect();
        let (mut lit_changes, mut rendus) = (Vec::new(), Vec::new());
        for (pos, kind) in vus {
            let mut pas = self.poste_vit(pos);
            let machine = shared::apport::machine_de(kind);
            if machine && ma::a_la_main(kind) {
                pas = DT;
            } else if machine && ma::a_bras(kind) && kind != shared::apport::PRESSE_FROMAGE {
                pas = pas.min(self.temps.pas.max(DT));
            }
            let effort = self.effort_de(pos, kind, pas, &bras);
            // Les derricks qui ont du petrole sous eux.
            let pompe = kind == shared::apport::DERRICK && self.suintement_sous(pos);
            let feu = !(machine && ma::sans_feu(kind));
            let vu = self.world.vecu.postes.get(&pos).map_or(0, |x| x.1);
            let Some(f) = self.world.furnaces.get_mut(&pos) else { continue };
            let etait = self.world.vecu.postes.contains_key(&pos) && f.burn > 0.0;
            // Ce que ce four fait de ce qu'il a, et combien il en fait d'un coup.
            let lot_de = |f: &world::Furnace| -> Option<(items::Id, u8, f64, u8)> {
                let (r, n, temps) = if kind == shared::apport::DERRICK { pompe.then_some((shared::apport::PETROLE, 1, ma::POMPE_TEMPS))? } else { shared::ro::donne(kind, f.input?.id)? };
                let place = match f.output {
                    None => items::max_stack(r),
                    Some(o) if o.id == r => items::max_stack(r).saturating_sub(o.n),
                    _ => 0,
                };
                let lot = f.input.map_or(1, |s| s.n).min(shared::temps::fournee(kind)).min(place / n.max(1));
                (lot > 0).then_some((r, n, temps, lot))
            };
            let mis = f.input.map_or(0, |s| s.n).min(shared::temps::fournee(kind));
            if mis > vu && vu > 0 {
                f.cook *= vu as f64 / mis as f64;
            }
            let mut reste = pas * effort;
            let mut lit = false;
            for _ in 0..10_000 {
                let Some((r, n, temps, lot)) = lot_de(f) else {
                    f.cook = 0.0;
                    lit = false;
                    break;
                };
                if !feu {
                    lit = effort > 0.0;
                } else {
                    if f.burn <= 0.0 {
                        let Some(fu) = f.fuel.filter(|s| craft::fuel(s.id) > 0.0) else {
                            f.cook = (f.cook - 2.0 * reste).max(0.0);
                            lit = false;
                            break;
                        };
                        f.burn = craft::fuel(fu.id);
                        f.burn_max = f.burn;
                        f.fuel = if fu.id == items::LAVA_BUCKET { Some(Stack::new(items::BUCKET, 1)) } else { (fu.n > 1).then_some(Stack { n: fu.n.saturating_sub(1), ..fu }) };
                    }
                    lit = true;
                }
                if reste <= 1e-9 {
                    break;
                }
                let d = reste.min((temps - f.cook).max(0.0)).min(if feu { f.burn } else { f64::MAX });
                f.cook += d;
                reste -= d;
                if feu {
                    f.burn -= d;
                    if f.burn < 1e-6 {
                        f.burn = 0.0;
                    }
                }
                if f.cook < temps - 1e-6 {
                    continue;
                }
                f.cook = 0.0;
                if let Some(inp) = f.input.filter(|_| kind != shared::apport::DERRICK) {
                    *self.world.furnace_xp.entry(pos).or_default() += craft::smelt_xp(inp.id) * lot as f64;
                    // Le seau de seve bout, le sirop reste, et le seau se rend.
                    let seau = (machine || inp.id == shared::apport::SEAU_SEVE).then(|| ma::rendu(inp.id)).flatten().map(|x| Stack::new(x, lot));
                    f.input = (inp.n > lot).then_some(Stack { n: inp.n.saturating_sub(lot), ..inp });
                    match (f.input, seau) {
                        (None, s) => f.input = s,
                        (_, Some(s)) => rendus.push((pos, s)),
                        _ => {}
                    }
                }
                f.output = Some(match f.output {
                    Some(o) => Stack { n: o.n + n * lot, ..o },
                    None => Stack::new(r, n * lot),
                });
            }
            if !feu {
                (f.burn, f.burn_max) = (lit as u8 as f64, 1.0);
            }
            let mis = f.input.map_or(0, |s| s.n).min(shared::temps::fournee(kind));
            if let Some(x) = self.world.vecu.postes.get_mut(&pos) {
                x.1 = mis;
            }
            lit_changes.push((pos, lit));
            if lit || etait {
                self.cont_dirty.insert(pos);
            }
        }
        for (pos, s) in rendus {
            self.drop_at_block([pos[0], pos[1] + 1, pos[2]], s);
        }
        for (pos, lit) in lit_changes {
            if let Some((b, m)) = self.world.get(pos).filter(|(b, m)| shared::ro::is_oven(*b) && (m & shared::ro::LIT != 0) != lit) {
                self.world.set(pos, b, (m & !shared::ro::LIT) | if lit { shared::ro::LIT } else { 0 });
                self.cont_dirty.insert(pos);
            }
        }
    }
}
