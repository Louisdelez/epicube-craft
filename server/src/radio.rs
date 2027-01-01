//! La radio du monde (docs/plan-science/05-electronique.md). Le noyau dit quelles ondes lance chaque machine et ce que ses
//! membranes rendent de celles qui l'atteignent ; ici, on porte les ondes d'une machine a l'autre a travers la Terre et le ciel, et
//! les sons jusqu'aux oreilles. La voix d'un joueur qui parle devant un micro sort de tous les postes ou le calcul la porte.
use super::*;
use sc::electronique::ondes::{self, Onde, Recue, Trajet};
use sc::machine::radio::{Epreuve, Quoi, Son};
use shared::science as sc;
use std::sync::mpsc::{channel, Receiver, TryRecvError};

type P3 = [i32; 3];

/// Jusqu'ou l'on ecoute une membrane, et jusqu'ou un micro prend une voix (m).
const PORTEE: f64 = 48.0;
/// La voix qui sert a mesurer un emetteur (dB) ; tout s'y ramene, puisque tout y est petit.
const FORTE: f64 = 100.0;
/// Une voix pleine echelle dans le chat vocal, a un metre de la bouche (dB) : une voix ordinaire, d'un vingtieme, en fait 68.
const PLEINE: f64 = 94.0;

/// Ce qu'une voix de cent decibels devant ce micro fait varier de l'onde : en calcul, ou connu.
enum Essai {
    EnCours(Receiver<f64>),
    Su(f64),
}

/// D'une membrane qui ecoute a une membrane qui parle : ce qu'on gagne de l'une a l'autre (dB), et ce qu'on ne depasse pas : une onde
/// ne varie jamais de plus que d'elle-meme.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Relais {
    pub micro: P3,
    pub sortie: P3,
    pub gain: f64,
    pub plafond: f64,
}

struct Ecoute {
    cle: (u64, Vec<(P3, i64, i64, bool)>),
    sons: Vec<Son>,
    /// De chaque micro du circuit, ce qu'en rendent ses haut-parleurs quand on y parle a 80 dB.
    voix: Vec<(P3, Vec<Son>)>,
}

#[derive(Default)]
pub(crate) struct Radio {
    /// Pour chaque micro d'un emetteur : la frequence et la puissance qu'avait l'onde, et ce que la voix en fait.
    essais: HashMap<P3, ([f64; 2], Essai)>,
    pub(crate) relais: Vec<Relais>,
    /// Les membranes qui chantent, et les emetteurs que chacune recoit.
    chantent: HashMap<P3, Vec<[f32; 2]>>,
    recoit: HashMap<P3, Vec<P3>>,
    /// Les ondes du dernier passage, en gros.
    vues: Vec<(P3, i64, i64)>,
    /// Ce que chaque circuit a rendu la derniere fois, et sous quelles ondes : tant que rien ne change, on ne recalcule pas.
    ecoutes: HashMap<P3, Ecoute>,
}

/// La resistivite de ce bloc de sol (ohm m) : de la terre humide, du sable sec, de la roche.
pub(crate) fn sol(b: blocks::B) -> Option<f64> {
    use blocks::*;
    Some(match b {
        AIR => return None,
        WATER => 30.0,
        GRASS | DIRT => 80.0,
        SAND | GRAVEL | shared::apport::SABLE_CORAIL => 1500.0,
        _ if matches!(shape(b), Shape::Cube) => match items::best_tool(b)? {
            items::SHOVEL => 120.0,
            items::PICK if !sc::masse(b) && !sc::electrique(b) => 5000.0,
            _ => return None,
        },
        _ => return None,
    })
}

impl Server {
    /// Ce que ces deux points ont entre eux de chemin, le long de la Terre (m), et vers ou part le second.
    fn chemin(&self, a: P3, b: P3) -> (f64, [f64; 3]) {
        let d = Vec3::new((b[0] - a[0]) as f64, (b[1] - a[1]) as f64, (b[2] - a[2]) as f64);
        let court = d.length();
        if shared::terre::globe(self.dim) {
            use shared::planete::globe;
            let [u, v] = [a, b].map(|p| globe::direction(p[0] as f64 + 0.5, p[2] as f64 + 0.5));
            let long = u.angle_between(v) * globe::RAYON;
            // Au loin, la grille ne dit plus la direction : on la lit sur la Terre.
            if long > 2000.0 {
                let e = (v - u * u.dot(v)).normalize_or_zero();
                let est = globe::direction(a[0] as f64 + 32.5, a[2] as f64 + 0.5) - u;
                let sud = globe::direction(a[0] as f64 + 0.5, a[2] as f64 + 32.5) - u;
                return (long, Vec3::new(e.dot(est.normalize_or_zero()), 0.0, e.dot(sud.normalize_or_zero())).normalize_or_zero().to_array());
            }
        }
        (court, d.normalize_or_zero().to_array())
    }

    /// Le sol sous ce point : sa conductivite (S/m), et combien de metres on en a au-dessus de la tete.
    fn pays_de_l_onde(&self, p: P3) -> (f64, f64) {
        let ici = |y: i32| self.world.get([p[0], y, p[2]]).and_then(|b| sol(b.0));
        let sous = (1..12).find_map(|k| ici(p[1] - k)).unwrap_or(100.0);
        let dessus = (1..64).filter(|k| ici(p[1] + k).is_some()).count();
        // En moyenne, sur le chemin de l'onde, le sol est humide plus bas.
        (1.0 / sous.min(500.0), dessus as f64)
    }

    /// Les membranes d'une machine.
    fn membranes(ch: &science::Chantier) -> Vec<P3> {
        ch.m.pieces.iter().filter(|(_, x)| !x.analyse.composants.membranes.is_empty()).map(|(p, _)| *p).collect()
    }

    /// Porte les ondes et les sons : deux fois par seconde, et des qu'une onde nait ou se tait.
    pub(crate) fn tick_radio(&mut self, rt: u64) {
        let ondes: Vec<(P3, Onde)> = self.world.science.chantiers.values().flat_map(|ch| ch.m.pieces.keys().next().into_iter().flat_map(|p| ch.m.ondes().map(|o| (*p, *o)))).collect();
        let vues: Vec<(P3, i64, i64)> = ondes.iter().map(|(p, o)| (*p, (o.f.ln() * 30.0) as i64, o.puissance.log10().round() as i64)).collect();
        let neuf = vues.len() != self.world.science.radio.vues.len() || vues.iter().zip(&self.world.science.radio.vues).any(|(a, b)| a.0 != b.0 || (a.1 - b.1).abs() > 1 || (a.2 - b.2).abs() > 1);
        if rt % 5 != 0 && !neuf {
            return;
        }
        let gens: Vec<P3> = self.clients.values().filter(|c| c.ready && c.dim == self.dim).map(|c| c.pos.map(|v| v.floor() as i32)).collect();
        let pres = |p: P3| gens.iter().any(|g| (0..3).map(|k| (g[k] - p[k]) as f64).map(|x| x * x).sum::<f64>() < PORTEE * PORTEE);
        let mut radio = std::mem::take(&mut self.world.science.radio);
        radio.vues = vues;
        self.eprouver(&mut radio, &pres);
        let mut relais = Vec::new();
        let mut chantent: HashMap<P3, Vec<[f32; 2]>> = HashMap::new();
        let mut recoit: HashMap<P3, Vec<P3>> = HashMap::new();
        let ecoutent: Vec<(u32, Vec<P3>)> = self.world.science.chantiers.iter().map(|(k, ch)| (*k, Self::membranes(ch))).filter(|(_, l)| l.iter().any(|p| pres(*p))).collect();
        let mut vieilles = std::mem::take(&mut radio.ecoutes);
        for (k, membranes) in ecoutent {
            let ch = &self.world.science.chantiers[&k];
            // Les ondes qui l'atteignent.
            let ici = *ch.m.pieces.keys().next().unwrap();
            let (conduit, dessus) = self.pays_de_l_onde(ici);
            let haut = self.soleil_en(ici);
            let mut recues: Vec<(P3, Recue)> = ondes.iter().filter_map(|(q, o)| {
                let (d, d_ou) = self.chemin(ici, *q);
                let (sol, enfoui) = self.pays_de_l_onde(*q);
                let t = Trajet { distance: d.max(3.0), sol: (conduit * sol).sqrt(), soleil: (0.5 * (haut + self.soleil_en(*q))).clamp(-1.0, 1.0).asin() };
                // La terre arrete l'onde : elle y perd les deux tiers a chaque epaisseur de peau.
                let peau = 503.0 / (o.f * t.sol).sqrt();
                let champ = ondes::champ(o.f, o.puissance, &t) * (-(dessus + enfoui) / peau).exp();
                let voix = radio.essais.iter().filter(|(p, e)| self.world.science.de.get(*p) == self.world.science.de.get(q) && matches!(e.1, Essai::Su(x) if x > 0.0)).count();
                (champ > 1e-9).then_some((*q, Recue { onde: Onde { voix: if voix > 0 { 1.0 } else { o.voix }, ..*o }, champ, d_ou }))
            }).collect();
            recues.sort_by(|a, b| b.1.champ.total_cmp(&a.1.champ));
            recues.truncate(12);
            let l: Vec<Recue> = recues.iter().map(|x| x.1).collect();
            let cle = (ch.m.empreinte(), recues.iter().map(|(q, r)| (*q, (r.onde.f.ln() * 400.0) as i64, (r.champ.ln() * 8.0) as i64, r.onde.voix > 0.0)).collect());
            let ecoute = vieilles.remove(&ici).filter(|e| e.cle == cle).unwrap_or_else(|| Ecoute {
                cle,
                sons: ch.m.entendre(&l, &|f| ondes::bruit(f, 6000.0, haut < 0.0)),
                voix: membranes.iter().filter(|_| membranes.len() > 1).map(|p| (*p, ch.m.parler(*p, 80.0))).collect(),
            });
            for s in &ecoute.sons {
                match s.quoi {
                    Quoi::Ton(f) => chantent.entry(s.ou).or_default().push([f as f32, s.db as f32]),
                    Quoi::Souffle => chantent.entry(s.ou).or_default().push([0.0, s.db as f32]),
                    Quoi::Voix => {}
                    Quoi::Onde(j) => {
                        let (q, r) = &recues[j];
                        for (micro, (_, e)) in radio.essais.iter().filter(|(p, _)| self.world.science.de.get(*p) == self.world.science.de.get(q)) {
                            if let Essai::Su(x) = e {
                                relais.push(Relais { micro: *micro, sortie: s.ou, gain: s.db + 20.0 * x.max(1e-9).log10() - FORTE, plafond: s.db });
                            }
                        }
                        // Une porteuse nue ne s'entend que quand elle nait ou se tait.
                        if r.onde.voix == 0.0 {
                            recoit.entry(s.ou).or_default().push(*q);
                            if !radio.recoit.get(&s.ou).is_some_and(|l| l.contains(q)) {
                                chantent.entry(s.ou).or_default().push([-1.0, s.db as f32]);
                            }
                        }
                    }
                }
            }
            // Dans un meme circuit : d'un micro a un haut-parleur.
            for (p, l) in &ecoute.voix {
                relais.extend(l.iter().filter(|s| s.ou != *p).map(|s| Relais { micro: *p, sortie: s.ou, gain: s.db - 80.0, plafond: 110.0 }));
            }
            radio.ecoutes.insert(ici, ecoute);
        }
        // Une onde qui se tait claque aussi.
        for (p, l) in &radio.recoit {
            if l.iter().any(|q| !recoit.get(p).is_some_and(|m| m.contains(q))) {
                chantent.entry(*p).or_default().push([-1.0, 20.0]);
            }
        }
        // Un haut-parleur qui chante devant un micro : sa note passe avec le reste.
        let notes: Vec<(P3, [f32; 2])> = chantent.iter().flat_map(|(p, l)| l.iter().filter(|s| s[0] > 0.0).map(|s| (*p, *s))).collect();
        for r in &relais {
            for (p, [f, db]) in &notes {
                let d = (0..3).map(|k| (p[k] - r.micro[k]) as f64).map(|x| x * x).sum::<f64>().sqrt();
                if *p != r.micro && *p != r.sortie && d < 12.0 {
                    let db = (r.gain + *db as f64 - 20.0 * d.max(0.1).log10()).min(r.plafond);
                    if db > 0.0 {
                        chantent.entry(r.sortie).or_default().push([*f, db as f32]);
                    }
                }
            }
        }
        let au = |p: P3| p.map(|v| v as f64 + 0.5);
        for p in radio.chantent.keys().filter(|p| !chantent.contains_key(*p)) {
            self.broadcast_near(ServerMsg::Sons { pos: au(*p), list: Vec::new() }, au(*p));
        }
        for (p, l) in &mut chantent {
            l.sort_by(|a, b| b[1].total_cmp(&a[1]));
            l.truncate(8);
            self.broadcast_near(ServerMsg::Sons { pos: au(*p), list: l.clone() }, au(*p));
        }
        (radio.relais, radio.chantent, radio.recoit) = (relais, chantent, recoit);
        self.world.science.radio = radio;
    }

    /// Mesure, sur un fil a part, ce qu'une voix devant chaque micro d'un emetteur fait de son onde ; un seul a la fois.
    fn eprouver(&self, radio: &mut Radio, pres: &dyn Fn(P3) -> bool) {
        let mut occupe = false;
        for (_, e) in radio.essais.values_mut() {
            if let Essai::EnCours(rx) = e {
                match rx.try_recv() {
                    Ok(x) => *e = Essai::Su(x),
                    Err(TryRecvError::Empty) => occupe = true,
                    Err(TryRecvError::Disconnected) => *e = Essai::Su(0.0),
                }
            }
        }
        let mut micros: Vec<P3> = Vec::new();
        for ch in self.world.science.chantiers.values() {
            let Some(o) = ch.m.ondes().filter(|o| o.ton == 0.0).max_by(|a, b| a.puissance.total_cmp(&b.puissance)) else { continue };
            for p in Self::membranes(ch) {
                micros.push(p);
                let vieux = radio.essais.get(&p).map(|e| e.0);
                let pareil = vieux.is_some_and(|[f, w]| (o.f / f - 1.0).abs() < 0.03 && (o.puissance / w).ln().abs() < 0.7);
                if pareil || occupe || !pres(p) {
                    continue;
                }
                let l = ch.m.epreuves(p, FORTE);
                if l.is_empty() {
                    continue;
                }
                let (tx, rx) = channel();
                occupe = true;
                std::thread::spawn(move || tx.send(l.into_iter().map(Epreuve::part).fold(0.0, f64::max)));
                radio.essais.insert(p, ([o.f, o.puissance], Essai::EnCours(rx)));
            }
        }
        radio.essais.retain(|p, _| micros.contains(p));
    }

    /// La voix d'un joueur, prise par les micros autour de lui, sort de chaque membrane ou ils la portent.
    pub(crate) fn voix_relayee(&self, id: u32, data: &[u8]) {
        let relais = &self.world.science.radio.relais;
        if relais.is_empty() {
            return;
        }
        let Some(c) = self.clients.get(&id).filter(|c| c.mode != shared::rules::SPECTATOR) else { return };
        let bouche = Vec3::from(c.pos) + Vec3::new(0.0, 1.5, 0.0);
        let fort = PLEINE + 20.0 * (shared::voice::level(&shared::voice::decode(data)) as f64).max(1e-6).log10();
        for r in relais {
            let d = bouche.distance(Vec3::from(r.micro.map(|v| v as f64 + 0.5)));
            if d > 16.0 {
                continue;
            }
            let db = (r.gain + fort - 20.0 * d.max(0.1).log10()).min(r.plafond);
            if db > 0.0 {
                let pos = r.sortie.map(|v| v as f64 + 0.5);
                self.broadcast_near(ServerMsg::VoixRelais { id, pos, gain: (db - fort) as f32, data: data.to_vec() }, pos);
            }
        }
    }

    /// Les ondes que lance la machine de cette piece, et les plus fortes de celles qui l'atteignent : pour l'oscilloscope.
    pub(crate) fn ondes_ici(&self, pos: P3) -> (Vec<Onde>, Vec<(Onde, f64)>) {
        let s = &self.world.science;
        let Some(k) = s.de.get(&pos).copied() else { return Default::default() };
        let siennes: Vec<Onde> = s.chantiers.get(&k).map(|ch| ch.m.ondes().copied().collect()).unwrap_or_default();
        let (conduit, _) = self.pays_de_l_onde(pos);
        let mut l: Vec<(Onde, f64)> = s.chantiers.iter().filter(|(q, _)| **q != k).flat_map(|(_, ch)| ch.m.pieces.keys().next().into_iter().flat_map(|q| ch.m.ondes().map(|o| (*q, *o)))).map(|(q, o)| {
            let t = Trajet { distance: self.chemin(pos, q).0.max(3.0), sol: conduit, soleil: self.soleil_en(pos).clamp(-1.0, 1.0).asin() };
            (o, ondes::champ(o.f, o.puissance, &t))
        }).filter(|x| x.1 > 1e-7).collect();
        l.sort_by(|a, b| b.1.total_cmp(&a.1));
        (siennes, l)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use blocks::*;
    use std::time::Instant;

    fn add(a: P3, b: P3) -> P3 {
        shared::signal::add(a, b)
    }
    fn joueur(srv: &mut Server, id: u32, pos: P3) -> Receiver<ServerMsg> {
        let (tx, rx) = channel();
        let mut c = Client::new(tx, pos.map(|v| v as f64 + 0.5));
        (c.ready, c.dim, c.name, c.account, c.on_ground) = (true, srv.dim, format!("J{id}"), [id as u8; 16], true);
        c.sent.extend((-6..=6).flat_map(|x| (-6..=6).map(move |z| ((pos[0] >> 4) + x, (pos[2] >> 4) + z))));
        srv.clients.insert(id, c);
        rx
    }
    /// Tant de battements ; rend ce qu'a dure le plus long, et leur moyenne (ms).
    fn vivre(srv: &mut Server, n: usize) -> (f64, f64) {
        let l: Vec<f64> = (0..n).map(|_| {
            let t = Instant::now();
            srv.tick_signal();
            t.elapsed().as_secs_f64() * 1e3
        }).collect();
        (l.iter().copied().fold(0.0, f64::max), l.iter().sum::<f64>() / n as f64)
    }
    fn meta(srv: &Server, p: P3) -> u8 {
        srv.world.get(p).map_or(0, |x| x.1)
    }
    fn sons(rx: &Receiver<ServerMsg>, ou: P3) -> Vec<Vec<[f32; 2]>> {
        rx.try_iter().filter_map(|m| match m {
            ServerMsg::Sons { pos, list } if pos == ou.map(|v| v as f64 + 0.5) => Some(list),
            _ => None,
        }).collect()
    }
    /// Ce que l'on attend au plus (s) d'un calcul fait sur un fil a part : une machine chargee y met bien plus longtemps qu'une autre.
    const PATIENCE: u64 = 180;
    /// Attend que le fil a part ait mesure tous les micros des emetteurs.
    fn mesurer(srv: &mut Server) {
        let depart = Instant::now();
        while depart.elapsed().as_secs() < PATIENCE {
            vivre(srv, 5);
            let e = &srv.world.science.radio.essais;
            if !e.is_empty() && e.values().all(|e| matches!(e.1, Essai::Su(_))) {
                vivre(srv, 5);
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        panic!("le micro ne se mesure pas");
    }

    #[test]
    fn la_vitrine_de_l_electronique_vit() {
        let mut srv = Server::new(7, None);
        let c = [8, 300, 8];
        let rx = joueur(&mut srv, 1, add(c, [0, 0, -3]));
        srv.batir_vitrine_elec(c);
        let a = |x: i32, y: i32, z: i32| add(c, [x, y, z]);
        println!("{} circuits ; mise en route {:.1?} ms", srv.world.science.chantiers.len(), vivre(&mut srv, 20));
        assert!(srv.world.science.chantiers.len() >= 7);
        // Le clignotant.
        let lampe = a(-6, 4, 2);
        let (mut fois, mut avant) = (0, meta(&srv, lampe) & 1);
        for _ in 0..120 {
            vivre(&mut srv, 1);
            let m = meta(&srv, lampe) & 1;
            fois += (m != avant) as i32;
            avant = m;
        }
        println!("la lampe a change {fois} fois en douze secondes");
        assert!((6..=10).contains(&fois));
        // Le bit : on le pousse d'un bouton, puis de l'autre.
        let bit = a(-3, 3, 10);
        for (x, allume) in [(-14, false), (-8, true), (-14, false)] {
            let b = a(x, 3, 10);
            srv.world.set(b, BUTTON, 1);
            vivre(&mut srv, 5);
            srv.world.set(b, BUTTON, 0);
            vivre(&mut srv, 5);
            assert_eq!(meta(&srv, bit) & 1 == 1, allume, "le bouton en {x}");
        }
        // La sirene se tait tant que son levier est ouvert.
        let (levier, ruban) = (a(14, 3, 2), a(11, 3, 2));
        assert!(sons(&rx, ruban).is_empty());
        srv.world.set(levier, LEVER, 1);
        let chante = |srv: &mut Server| {
            let (depart, mut t, mut n, mut bon) = (Instant::now(), (0.0f64, 0.0), 0.0, 0);
            while depart.elapsed().as_secs() < PATIENCE && bon < 5 {
                let l = vivre(srv, 5);
                (t, n) = ((t.0.max(l.0), t.1 + l.1), n + 1.0);
                if let Some(l) = sons(&rx, ruban).last() {
                    println!("sirene : {l:?} apres {:.1?}", depart.elapsed());
                }
                // (Elle part plus haut, et descend a sa note.)
                bon = if srv.world.science.radio.chantent.get(&ruban).is_some_and(|l| l.iter().any(|x| (400.0..470.0).contains(&x[0]))) { bon + 1 } else { 0 };
                std::thread::sleep(std::time::Duration::from_millis(100));
            }
            (depart.elapsed(), t.0, t.1 / n, srv.world.science.radio.chantent.get(&ruban).cloned().unwrap_or_default())
        };
        let (duree, pire, moyen, l) = chante(&mut srv);
        println!("sirene : {l:?} au bout de {duree:.1?} ; un battement dure {pire:.1} ms au plus, {moyen:.1} en moyenne");
        assert!(l.len() == 1 && (300.0..700.0).contains(&l[0][0]) && l[0][1] > 35.0);
        srv.world.set(levier, LEVER, 0);
        // (Au rythme du jeu : ce circuit se calcule sur un fil a part, qui finit d'abord ce qu'il avait commence.)
        let (depart, mut dernier) = (Instant::now(), None);
        while depart.elapsed().as_secs() < PATIENCE {
            vivre(&mut srv, 1);
            std::thread::sleep(std::time::Duration::from_millis(50));
            dernier = sons(&rx, ruban).pop().or(dernier);
            if dernier.as_ref().is_some_and(|l| l.is_empty()) {
                break;
            }
        }
        println!("elle se tait au bout de {:.1?}", depart.elapsed());
        assert!(dernier.is_some_and(|l| l.is_empty()), "elle s'arrete");
        // L'emetteur, et ses deux postes.
        mesurer(&mut srv);
        println!("au repos : {:.1?} ms", vivre(&mut srv, 50));
        for r in &srv.world.science.radio.relais {
            println!("{r:?}");
        }
        let (micro, fort, cristal) = (a(-6, 6, 31), a(4, 4, 20), a(-11, 1, 20));
        let gain = |srv: &Server, sortie: P3| srv.world.science.radio.relais.iter().find(|r| r.micro == micro && r.sortie == sortie).map(|r| r.gain);
        let (fort_, cristal_) = (gain(&srv, fort).expect("le poste a transistors"), gain(&srv, cristal).expect("le poste a galene"));
        assert!(fort_ > cristal_ + 30.0);
        // Une voix devant le micro de l'emetteur sort des postes ; devant celui de la sono, du sien.
        srv.clients.get_mut(&1).unwrap().pos = [micro[0] as f64 + 0.5, micro[1] as f64 - 1.0, micro[2] as f64 + 1.0];
        let voix = shared::voice::encode(&(0..320).map(|k| 0.1 * (k as f32 * 0.4).sin()).collect::<Vec<f32>>());
        rx.try_iter().for_each(drop);
        srv.voix_relayee(1, &voix);
        let l: Vec<([f64; 3], f32)> = rx.try_iter().filter_map(|m| if let ServerMsg::VoixRelais { pos, gain, .. } = m { Some((pos, gain)) } else { None }).collect();
        println!("la voix sort de {l:?}");
        assert!(l.iter().any(|x| x.0 == fort.map(|v| v as f64 + 0.5)));
        assert!(srv.world.science.chantiers.values().all(|c| c.m.pieces.values().all(|p| !p.casse.contains(&true))), "rien ne casse");
        // L'oscilloscope sur le transistor de l'emetteur.
        let (l, periode, points) = srv.osciller(a(-8, 2, 31));
        println!("{l:?}, {periode} s, {} points", points.len());
        assert!((1.0 / periode - 1.74e6).abs() < 1e5 && points.len() > 50 && l.len() >= 4);
        // Sur un simple cable, la tension face au moins de la pile : douze volts sur l'un, zero sur l'autre.
        let ch = &srv.world.science.chantiers[&srv.world.science.de[&fort]];
        let cables: Vec<P3> = ch.m.pieces.iter().filter(|(_, x)| x.analyse.plan.nom.contains("âble")).map(|(p, _)| *p).collect();
        let volts: Vec<f32> = cables.iter().map(|p| srv.osciller(*p)).filter(|x| x.1 == 0.0).map(|x| x.2.last().unwrap()[1]).collect();
        println!("{} cables, de {:?} a {:?} V", cables.len(), volts.iter().copied().fold(f32::INFINITY, f32::min), volts.iter().copied().fold(f32::NEG_INFINITY, f32::max));
        let pile = *ch.m.blocs.iter().find(|(_, b)| matches!(b.role, sc::machine::Role::Source { .. })).unwrap().0;
        assert!((11.5..12.1).contains(&srv.osciller(pile).2[0][1]), "la batterie : {:?}", srv.osciller(pile));
        assert!(volts.iter().any(|v| (11.5..12.1).contains(v)) && volts.iter().any(|v| v.abs() < 0.01));
        // Le mat du poste coupe a son pied : il n'entend plus rien.
        srv.world.set(a(12, 3, 20), AIR, 0);
        vivre(&mut srv, 10);
        assert!(gain(&srv, fort).is_none_or(|g| g < fort_ - 20.0));
    }
}
