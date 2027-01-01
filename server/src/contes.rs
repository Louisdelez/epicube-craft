//! Les conteurs et leurs quetes, le pont entre le Japon et les USA (lot H16), et le carnet de route qui se remplit
//! tout seul (lot H17).
//!
//! - Chaque soir, dans une ville ou se trouve un joueur, un feu s'allume pres de la place. Un habitant y raconte une
//!   histoire de buveurs d'eau de pluie et de geants : John Henry, Paul Bunyan, Johnny Appleseed ou Pecos Bill. Chacune
//!   finit par un defi.
//! - Au port baleinier vit Manzo, inspire de Nakahama Manjiro, le naufrage qui vecut entre deux pays. Il donne les
//!   deux quetes du pont : « Deux arbres » et « Le cadeau ».
//! - Chaque conte fini donne son objet de legende (voir `heros`) ; celui de John Henry dit ou l'attend son marteau.
use super::*;
use crate::commune::{cle, Ambiance, BOURG};
use crate::vie::{Pose, Quete};
use glam::DVec3 as Vec3;
use shared::apport as ap;
use shared::mobs as mk;
use shared::carnet;
use shared::usa::dits::dit;
use shared::woods as w;

// Les quatre premiers contes (Henry, Bunyan, Appleseed, Pecos) portent les numeros 0 a 3.
pub(crate) const DEUX_ARBRES: u8 = 4;
pub(crate) const CADEAU: u8 = 5;

/// Ce que l'on compte pour les quetes.
pub(crate) const ROCHE: u8 = 0;
pub(crate) const TRONC: u8 = 1;
pub(crate) const POMMIER: u8 = 2;
pub(crate) const DOMPTE: u8 = 3;

/// Les deux moitiés de « Deux arbres » : le cornouiller au Japon, le cerisier en Amerique.
const AU_JAPON: u32 = 1;
const EN_AMERIQUE: u32 = 2;

pub(crate) const PONT: u8 = 4;
pub(crate) const CABRI: u8 = 5;

/// Les contes de la Suisse, par leur rang.
pub(crate) const POMME: u8 = 6;
pub(crate) const PONT_D_UNE_NUIT: u8 = 7;
pub(crate) const PETITE_FILLE: u8 = 9;
pub(crate) const LONGUEUR_DU_PONT: u32 = 40;

/// Une quete : son nom, ce qu'elle demande, ce qu'elle compte, combien, et le temps qu'elle laisse (ticks ; 0 : tout).
struct Defi {
    nom: &'static str,
    quoi: &'static str,
    compte: u8,
    but: u32,
    temps: u64,
    /// Ce qu'elle donne en plus du prix de tous.
    cadeau: Option<items::Id>,
}

const DEFIS: [Defi; 15] = [
    Defi { nom: "Contre la machine", quoi: "percez 120 blocs de roche en cinq minutes", compte: ROCHE, but: 120, temps: 6000, cadeau: None },
    Defi { nom: "Le bûcheron géant", quoi: "abattez 64 troncs de séquoia, de douglas ou de pin", compte: TRONC, but: 64, temps: 0, cadeau: None },
    Defi { nom: "Des pommiers partout", quoi: "plantez 10 pousses de pommier", compte: POMMIER, but: 10, temps: 0, cadeau: None },
    Defi { nom: "Plus têtu qu'un mustang", quoi: "domptez 2 montures sauvages", compte: DOMPTE, but: 2, temps: 0, cadeau: None },
    Defi { nom: "Deux arbres", quoi: "plantez un cornouiller au Japon et un cerisier en Amérique", compte: 255, but: 3, temps: 0, cadeau: None },
    Defi { nom: "Le cadeau", quoi: "portez le plan du télégraphe à un forgeron du Japon", compte: 255, but: 1, temps: 0, cadeau: None },
    // Les quatre contes de la Suisse, puis les quetes de ceux qui vont d'un pays a l'autre (voir `passeurs`).
    Defi { nom: "La pomme", quoi: "abattez une pomme sur son poteau, à quarante blocs, d'un seul trait", compte: 255, but: 1, temps: 0, cadeau: None },
    Defi { nom: "Le pont d'une nuit", quoi: "avant l'aube, quarante blocs de pierre au-dessus du vide ; puis une chèvre passe la première", compte: PONT, but: LONGUEUR_DU_PONT, temps: 0, cadeau: None },
    Defi { nom: "Les trois cabris", quoi: "faites naître trois petits bouquetins", compte: CABRI, but: 3, temps: 0, cadeau: Some(ap::CLOCHETTE_CIMES) },
    Defi { nom: "La petite fille de l'alpage", quoi: "ramenez l'enfant à un alpage", compte: 255, but: 1, temps: 0, cadeau: Some(ap::BONNET_NEZ_NOIR) },
    Defi { nom: "Le chaudron", quoi: "posez le chaudron dans la prairie, en Amérique, puis revenez le dire", compte: 255, but: 1, temps: 0, cadeau: Some(ap::BREDZON) },
    Defi { nom: "L'heure de Yokohama", quoi: "réglez la montre sur la cloche d'un temple du Japon, puis rapportez-la", compte: 255, but: 1, temps: 0, cadeau: Some(ap::MONTRE_REPETITION) },
    Defi { nom: "Le refuge de l'arête", quoi: "bâtissez sur une arête un toit, un lit et un feu, puis revenez le dire", compte: 255, but: 1, temps: 0, cadeau: Some(ap::GANTS_GUIDE) },
    Defi { nom: "La montagne de l'histoire", quoi: "menez la voyageuse là où pousse l'edelweiss", compte: 255, but: 1, temps: 0, cadeau: Some(ap::PELERINE_LODEN) },
    Defi { nom: "Huit vaches", quoi: "faites passer huit vaches brunes en Amérique, puis revenez le dire", compte: 255, but: 1, temps: 0, cadeau: Some(ap::SONNAILLE) },
];

/// Un recit en cours : qui raconte, ou, lequel, la phrase suivante et quand.
pub(crate) struct Recit {
    pub conteur: u32,
    pub feu: Vec3,
    pub conte: usize,
    pub ligne: usize,
    pub quand: u64,
    /// Le monde, le pays et l'heure ou il se dit.
    pub la: (shared::terre::Terre, bourgs::Ici),
}

/// Le temps de dire une phrase (ticks).
const PHRASE: u64 = 90;
/// L'etiquette de Manzo.
const MANZO: &str = "manzo";

/// Ce defi vient-il d'un conte, qu'on accepte d'un clic ?
fn conte_de(k: u8) -> bool {
    shared::terre::NATIONS.iter().filter_map(|n| n.commune).any(|c| c.contes.iter().any(|x| x.defi == k))
}

impl Server {
    /// Le temps du monde, en ticks depuis le premier matin.
    fn instant(&self) -> u64 {
        self.jour_ici() * 24_000 + self.heure_du_jour() as u64
    }

    pub(crate) fn tick_contes(&mut self) {
        if self.tick % 20 == 13 {
            // Les contes, les legendes et leurs quetes sont de l'Astral ; sur la Terre, on n'en dit pas.
            if !self.sur_la_terre() && self.commune().is_some_and(|c| c.veillees) {
                for a in self.ambiances_ici() {
                    self.veillee(&a);
                }
            }
            self.manzo();
            self.delais();
            self.legendes_dues();
        }
        self.raconter();
        if self.tick % 40 == 17 {
            self.remplir_les_carnets();
        }
    }

    // ------------------------------------------------------------------------------------------------ la veillee

    /// Le feu du soir et son conteur.
    fn veillee(&mut self, a: &Ambiance) {
        let t = self.heure_du_jour();
        let soir = (12_400.0..17_500.0).contains(&t);
        if !soir {
            if let Some(p) = self.vie.veillees.remove(&a.cle) {
                self.defaire(&p);
            }
            self.conteurs.remove(&a.cle);
            return;
        }
        if !self.vie.veillees.contains_key(&a.cle) {
            let base = [a.place.x.floor() as i32, a.place.y as i32, a.place.z.floor() as i32];
            // Un coin libre de la place, sur un sol plein.
            let lieu = (3..=12i32).flat_map(|r| (0..16).map(move |k| { let a = (k as f64 + 2.0) / 16.0 * std::f64::consts::TAU; [(a.cos() * r as f64).round() as i32, (a.sin() * r as f64).round() as i32] })).find_map(|d| {
                (-2..=2).map(|y| [base[0] + d[0], base[1] + y, base[2] + d[1]]).find(|p| {
                    let vide = |q: [i32; 3]| self.world.get(q).is_some_and(|b| b.0 == AIR);
                    let sol = self.porte([p[0], p[1] - 1, p[2]]);
                    let voisins = shared::signal::DIRS4.iter().all(|f| vide([p[0] + f[0], p[1], p[2] + f[2]]));
                    sol && vide(*p) && vide([p[0], p[1] + 1, p[2]]) && voisins
                })
            });
            let Some(p) = lieu else { return };
            let bloc = (p, blocks::IRORI, 1);
            if self.poser_libre(bloc) {
                self.vie.veillees.insert(a.cle.clone(), Pose { jour: self.jour_ici(), rect: [p[0], p[2], p[0], p[2]], y: p[1], blocs: vec![bloc] });
            }
        }
        let Some(feu) = self.vie.veillees.get(&a.cle).and_then(|p| p.blocs.first()).map(|b| Vec3::new(b.0[0] as f64 + 0.5, b.0[1] as f64, b.0[2] as f64 + 0.5)) else { return };
        let encore = self.conteurs.get(&a.cle).is_some_and(|c| self.mobs.iter().any(|m| m.id == c.0 && m.hp > 0.0));
        if !encore {
            // L'instituteur raconte volontiers ; sinon, le plus ancien du village.
            let qui = self.mobs.iter().filter(|m| m.kind == mk::VILLAGER && m.age >= 0.0 && m.pos.distance(a.place) <= BOURG && m.tags.is_empty()).min_by_key(|m| (m.folk.prof != shared::registre::PAYS + 10, m.id)).map(|m| m.id);
            let Some(id) = qui else { return };
            self.conteurs.insert(a.cle.clone(), (id, feu));
            if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id && m.folk.asleep) {
                // Le conteur se couche apres l'histoire.
                m.folk.asleep = false;
            }
        }
        let Some((id, feu)) = self.conteurs.get(&a.cle).copied() else { return };
        let jour = self.jour_ici();
        if self.vie.contes.get(&a.cle) == Some(&jour) || self.recits.iter().any(|r| r.conteur == id) {
            return;
        }
        let la = self.mobs.iter().any(|m| m.id == id && m.pos.distance(feu) < 5.0);
        let public = self.presents().iter().any(|x| x.1.distance(feu) < 8.0);
        if la && public {
            let n = self.commune().map_or(0, |c| c.contes.len());
            if n == 0 {
                return;
            }
            self.vie.contes.insert(a.cle.clone(), jour);
            let conte = (shared::util::hash(a.place.x as i32, 0xC047, a.place.z as i32, 1) as u64 + jour) as usize % n;
            self.recits.push(Recit { conteur: id, feu, conte, ligne: 0, quand: self.tick + 20, la: (self.dim, self.ici) });
        }
    }

    /// La phrase suivante de chaque recit, a ceux qui sont autour du feu.
    fn raconter(&mut self) {
        let mut l = std::mem::take(&mut self.recits);
        l.retain_mut(|r| {
            if self.tick < r.quand || r.la != (self.dim, self.ici) {
                return true;
            }
            let public: Vec<u32> = self.presents().into_iter().filter(|x| x.1.distance(r.feu) < 14.0).map(|x| x.0).collect();
            if public.is_empty() || !self.mobs.iter().any(|m| m.id == r.conteur && m.hp > 0.0) {
                return false;
            }
            let Some(conte) = self.commune().and_then(|c| c.contes.get(r.conte)) else { return false };
            let Some(phrase) = conte.phrases.get(r.ligne) else {
                let d = &DEFIS[conte.defi as usize];
                for id in public {
                    if self.quete_de(id, conte.defi).is_some_and(|q| q.fini) {
                        continue;
                    }
                    self.tell(id, &dit("Défi « {} » : {}.", &[d.nom, d.quoi]), shared::proto::chat::INFO);
                    self.tell(id, &shared::texte::event(shared::texte::EV_RUN, &format!("/quete accepter {}", conte.defi + 1), &dit("[ Relever le défi ]", &[])), shared::proto::chat::INFO);
                }
                return false;
            };
            for id in public {
                self.tell(id, &dit(phrase, &[]), shared::proto::chat::INFO);
            }
            self.sound([r.feu.x as i32, r.feu.y as i32, r.feu.z as i32], shared::proto::sound::FOLK, 0);
            r.ligne += 1;
            r.quand = self.tick + PHRASE;
            true
        });
        l.append(&mut self.recits);
        self.recits = l;
    }

    // ------------------------------------------------------------------------------------------------ les quetes

    pub(crate) fn quete_de(&self, id: u32, k: u8) -> Option<&Quete> {
        self.vie.quetes.get(&self.compte_de(id)?)?.get(&k)
    }

    /// Cette quete est-elle prise, et pas finie ?
    pub(crate) fn quete_en_cours(&self, id: u32, k: u8) -> bool {
        !self.vie.quetes.is_empty() && self.quete_de(id, k).is_some_and(|q| !q.fini)
    }

    pub(crate) fn commencer(&mut self, id: u32, k: u8) {
        let (Some(qui), maintenant) = (self.compte_de(id), self.instant()) else { return };
        let d = &DEFIS[k as usize];
        // Le pont se batit en une nuit : jusqu'a la prochaine aube.
        let fin = if k == PONT_D_UNE_NUIT { (self.jour_ici() + 1) * 24_000 } else if d.temps > 0 { maintenant + d.temps } else { 0 };
        self.vie.quetes.entry(qui).or_default().insert(k, Quete { fait: 0, fin, fini: false });
        self.tell(id, &dit("Quête commencée : {} ({}).", &[d.nom, d.quoi]), shared::proto::chat::INFO);
    }

    /// `/quete` : ou l'on en est ; `/quete accepter n` : releve un defi.
    pub(crate) fn cmd_quete(&mut self, id: u32, args: &[&str]) -> Result<String, String> {
        match args {
            ["accepter" | "accept", n] => {
                let k = n.parse::<usize>().ok().and_then(|n| n.checked_sub(1)).filter(|k| conte_de(*k as u8)).ok_or_else(|| dit("Cette quête n'existe pas.", &[]))?;
                if self.quete_de(id, k as u8).is_some_and(|q| q.fini) {
                    return Err(dit("Vous avez déjà fini cette quête.", &[]));
                }
                self.commencer(id, k as u8);
                self.quete_commencee(id, k as u8);
                Ok(String::new())
            }
            _ => {
                let qui = self.compte_de(id).unwrap_or_default();
                let l: Vec<String> = self.vie.quetes.get(&qui).into_iter().flatten().map(|(k, q)| {
                    let d = &DEFIS[(*k as usize).min(DEFIS.len() - 1)];
                    if q.fini { dit("{} : fini", &[d.nom]) } else if d.compte == 255 { dit("{} : {}", &[d.nom, d.quoi]) } else { dit("{} : {} sur {}", &[d.nom, &q.fait.to_string(), &d.but.to_string()]) }
                }).collect();
                if l.is_empty() { Ok(dit("Aucune quête en cours. Le soir, écoutez les conteurs autour du feu.", &[])) } else {
                    for x in l {
                        self.tell(id, &x, shared::proto::chat::INFO);
                    }
                    Ok(String::new())
                }
            }
        }
    }

    /// Le joueur vient de faire `n` fois cela : les quetes qui le comptent avancent.
    pub(crate) fn compter(&mut self, id: u32, quoi: u8, n: u32) {
        let Some(qui) = self.compte_de(id) else { return };
        let Some(l) = self.vie.quetes.get_mut(&qui) else { return };
        let mut avance = Vec::new();
        for (k, q) in l.iter_mut().filter(|(k, q)| !q.fini && DEFIS[(**k as usize).min(DEFIS.len() - 1)].compte == quoi) {
            q.fait += n;
            avance.push((*k, q.fait));
        }
        for (k, fait) in avance {
            let d = &DEFIS[k as usize];
            if fait >= d.but && k == PONT_D_UNE_NUIT {
                self.pont_fini(id);
            } else if fait >= d.but {
                self.finir(id, k);
            } else if fait % (d.but / 8).max(1) == 0 {
                self.info(id, &dit("{} : {} sur {}", &[d.nom, &fait.to_string(), &d.but.to_string()]));
            }
        }
    }

    pub(crate) fn finir(&mut self, id: u32, k: u8) {
        let Some(qui) = self.compte_de(id) else { return };
        if let Some(q) = self.vie.quetes.entry(qui).or_default().get_mut(&k) {
            q.fini = true;
        }
        let d = &DEFIS[k as usize];
        self.tell(id, &dit("Quête finie : {} !", &[d.nom]), shared::proto::chat::INFO);
        // Le prix, dans la monnaie de ceux qui l'ont demandee.
        let prix = if k <= CADEAU { shared::usa::ouvrages::COMMUNE.prix } else { shared::suisse::ouvrages::COMMUNE.prix };
        for (o, n) in prix.iter().copied().chain(d.cadeau.map(|c| (c, 1))) {
            self.give(id, Stack::new(o, n));
        }
        self.give_xp(id, 60);
        self.legendes_dues();
        // John Henry n'a pas legue son marteau : la machine l'a garde, au fond d'un tunnel.
        if k == 0 {
            self.tell(id, &dit("« Son marteau ? Il est resté dans le tunnel, avec la machine. On dit qu'elle tourne encore, dans les montagnes de l'est. »", &[]), shared::proto::chat::INFO);
        }
        if let Some(p) = self.clients.get(&id).map(|c| Vec3::from(c.pos)) {
            self.fusee(p + Vec3::Y * 2.0, &[4, 1, 11]);
        }
    }

    /// Le temps est passe : la machine a gagne, on peut recommencer.
    fn delais(&mut self) {
        let t = self.instant();
        for (id, _) in self.presents() {
            let Some(qui) = self.compte_de(id) else { continue };
            let Some(l) = self.vie.quetes.get_mut(&qui) else { continue };
            let perdues: Vec<u8> = l.iter().filter(|(_, q)| !q.fini && q.fin > 0 && (t > q.fin || t + 24_000 < q.fin)).map(|(k, _)| *k).collect();
            for k in perdues {
                l.remove(&k);
                let mot = if k == PONT_D_UNE_NUIT { "L'aube est là, le pont n'est pas fini : le diable ricane. Revenez écouter le conteur." } else { "La machine a gagné cette fois. Revenez écouter le conteur pour la défier encore." };
                self.tell(id, &dit(mot, &[]), shared::proto::chat::INFO);
                return;
            }
        }
    }

    /// Un bloc casse par un joueur : la roche de John Henry, les troncs de Paul Bunyan.
    pub(crate) fn casse_pour_quete(&mut self, id: u32, b: blocks::B) {
        if self.vie.quetes.is_empty() {
            return;
        }
        if w::log_of(b).is_some_and(|e| matches!(e, w::SEQUOIA | w::SEQUOIA_COTIER | w::DOUGLAS | w::PIN_LONG | w::PONDEROSA)) {
            self.compter(id, TRONC, 1);
        } else if blocks::opaque(b) && items::best_tool(b) == Some(items::PICK) {
            self.compter(id, ROCHE, 1);
        }
    }

    /// Une pousse plantee : les pommiers de Johnny Appleseed, et les deux arbres du pont.
    pub(crate) fn plante_pour_quete(&mut self, id: u32, b: blocks::B) {
        let Some(e) = w::sapling_of(b) else { return };
        if e == w::POMMIER {
            self.compter(id, POMMIER, 1);
        }
        let pont = self.nation_ici().and_then(|n| n.pont);
        let part = match e {
            w::CORNOUILLER if self.pays_ici() == shared::terre::JAPON => AU_JAPON,
            _ if pont.is_some_and(|p| p.0 == e) => EN_AMERIQUE,
            _ => return,
        };
        let Some(q) = self.compte_de(id).and_then(|c| self.vie.quetes.get_mut(&c)?.get_mut(&DEUX_ARBRES)).filter(|q| !q.fini && q.fait & part == 0) else { return };
        q.fait |= part;
        let tout = q.fait == AU_JAPON | EN_AMERIQUE;
        self.tell(id, &dit(if part == AU_JAPON { "Un cornouiller d'Amérique pousse au Japon, comme en 1915." } else { "Un cerisier du Japon pousse en Amérique, comme en 1912." }, &[]), shared::proto::chat::INFO);
        if tout {
            self.tell(id, &dit("Les deux arbres sont en terre. Allez le dire à Manzō, au port baleinier.", &[]), shared::proto::chat::INFO);
        }
    }

    // ------------------------------------------------------------------------------------------------- le pont

    /// Manzo vit au port : il y est des qu'un joueur s'en approche, une fois pour toutes.
    fn manzo(&mut self) {
        let Some((_, sorte)) = self.nation_ici().and_then(|n| n.pont) else { return };
        for a in self.ambiances_ici() {
            if self.vie.manzos.contains(&a.cle) {
                continue;
            }
            let (x, z) = (a.place.x as i32, a.place.z as i32);
            let port = self.villes_ici(x, z, x, z).into_iter().any(|v| cle(self.dim, &v) == a.cle && v.sorte.mot() == sorte);
            if !port {
                continue;
            }
            let corps = self.habitant_ici();
            let id = self.next_drop;
            let p = self.se_tenir(a.place + Vec3::new(2.0, 0.0, -3.0));
            self.spawn_mob(corps, p, 0.0, mk::max_hp(mk::VILLAGER));
            if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
                m.folk = village::Folk::of(shared::registre::PAYS + 13, id as u64);
                m.folk.set_corps(corps);
                (m.folk.level, m.folk.xp) = (2, 10);
                m.tags.push(MANZO.to_string());
                m.name = Some("Manzō".to_string());
                self.vie.manzos.insert(a.cle.clone());
            }
        }
    }

    /// Un mot a Manzo, ou le plan tendu a un forgeron du Japon. Vrai si le geste etait pour la quete.
    pub(crate) fn parler(&mut self, id: u32, mob: u32) -> bool {
        let Some((est_manzo, metier, pos)) = self.mobs.iter().find(|m| m.id == mob && m.kind == mk::VILLAGER && m.hp > 0.0).map(|m| (m.tags.iter().any(|t| t == MANZO), m.folk.prof, m.pos)) else { return false };
        if self.clients.get(&id).is_none_or(|c| c.dead || c.sneaking || c.eye().distance(pos) > 6.0) {
            return false;
        }
        if self.parler_au_passeur(id, mob) {
            return true;
        }
        if !est_manzo {
            return self.donner_le_plan(id, metier);
        }
        let dis = |s: &Server, t: &str| s.tell(id, &dit(t, &[]), shared::proto::chat::INFO);
        let (arbres, cadeau) = (self.quete_de(id, DEUX_ARBRES).cloned(), self.quete_de(id, CADEAU).cloned());
        match (arbres, cadeau) {
            (None, _) => {
                dis(self, "Manzō : « J'avais quatorze ans quand la tempête m'a pris. Un baleinier d'ici m'a ramassé sur un rocher. J'ai deux pays, maintenant. »");
                dis(self, "Manzō : « Plante ce cornouiller au Japon. Rapporte un cerisier, et plante-le ici. Un arbre, ça parle toutes les langues. »");
                self.commencer(id, DEUX_ARBRES);
                self.give(id, Stack::new(w::sapling(w::CORNOUILLER) as shared::items::Id, 2));
            }
            (Some(q), _) if !q.fini && q.fait == AU_JAPON | EN_AMERIQUE => {
                dis(self, "Manzō : « Les deux ont pris ? Alors ils fleuriront la même semaine, et quelqu'un, là-bas, pensera à ici. Merci. »");
                self.finir(id, DEUX_ARBRES);
                self.decouvrir_mot(id, "manjiro");
            }
            (Some(q), _) if !q.fini => dis(self, "Manzō : « Un cornouiller là-bas, un cerisier ici. Prends ton temps : les arbres prennent le leur. »"),
            (_, None) => {
                dis(self, "Manzō : « Tu as vu nos fils sur les poteaux ? Une phrase y court plus vite qu'un cheval. Porte ce plan à un forgeron du Japon : c'est un cadeau. »");
                self.commencer(id, CADEAU);
                self.give(id, Stack::new(ap::PLAN_TELEGRAPHE, 1));
            }
            (_, Some(c)) if !c.fini => {
                dis(self, "Manzō : « Le plan, un forgeron, le Japon. Tu ne l'as pas perdu, au moins ? »");
                if self.clients.get(&id).is_some_and(|c| !c.inv.iter().flatten().any(|s| s.id == ap::PLAN_TELEGRAPHE)) {
                    self.give(id, Stack::new(ap::PLAN_TELEGRAPHE, 1));
                }
            }
            // Tout est fait : il commerce comme un autre.
            _ => return false,
        }
        self.sound([pos.x as i32, pos.y as i32, pos.z as i32], shared::proto::sound::FOLK, 0);
        true
    }

    fn donner_le_plan(&mut self, id: u32, metier: shared::trade::Metier) -> bool {
        let forgeron = matches!(metier, shared::trade::TOOLSMITH | shared::trade::ARMORER | shared::trade::WEAPONSMITH);
        if self.pays_ici() != shared::terre::JAPON || !forgeron || self.quete_de(id, CADEAU).is_none_or(|q| q.fini) {
            return false;
        }
        let Some(c) = self.clients.get_mut(&id).filter(|c| c.held() == Some(ap::PLAN_TELEGRAPHE)) else { return false };
        c.inv[c.sel] = None;
        c.inv_dirty = true;
        self.tell(id, &dit("Le forgeron déroule le plan, longtemps. « Un fil, et la voix passe la montagne… Dites-leur que nous l'essaierons demain. »", &[]), shared::proto::chat::INFO);
        self.finir(id, CADEAU);
        true
    }

    // ------------------------------------------------------------------------------------- le carnet de route

    /// Ce que chaque joueur porte, voit et traverse entre dans le carnet du pays d'ou cela vient.
    fn remplir_les_carnets(&mut self) {
        for (id, p) in self.presents() {
            for (n, carnet) in carnet::tous(self.dim) {
                let Some(c) = self.clients.get(&id).filter(|c| c.mode != shared::rules::SPECTATOR) else { continue };
                let mut trouve: Vec<usize> = c.inv.iter().chain(c.armor.iter()).chain([&c.offhand]).flatten().filter_map(|s| (carnet.de_la_chose)(shared::portage::chose(s))).collect();
                // Les betes et les lieux se notent chez eux.
                if n.terre == self.dim || shared::terre::globe(self.dim) {
                    trouve.extend(self.mobs.iter().filter(|m| m.pos.distance(p) < 12.0).filter_map(|m| (carnet.de_la_bete)(m.skin)));
                }
                if n.terre == self.dim {
                    let lieux = (carnet.lieux)(self.world.graine(), p.x as i32, p.y as i32, p.z as i32);
                    trouve.extend(lieux.into_iter().filter_map(|l| (carnet.rang)(&l)));
                }
                self.decouvrir(id, n, carnet, trouve);
            }
        }
    }

    /// Un mot du carnet du pays ou l'on est ou, a defaut, du premier qui le connait.
    pub(crate) fn decouvrir_mot(&mut self, id: u32, mot: &str) {
        if let Some((n, carnet, k)) = carnet::tous(self.dim).find_map(|(n, c)| Some((n, c, (c.rang)(mot)?))) {
            self.decouvrir(id, n, carnet, vec![k]);
        }
    }

    fn decouvrir(&mut self, id: u32, n: &shared::terre::Nation, carnet: &carnet::Carnet, lignes: Vec<usize>) {
        if lignes.is_empty() {
            return;
        }
        let Some(qui) = self.compte_de(id) else { return };
        let mien = self.vie.carnets.entry(qui).or_default();
        let avant = mien.len();
        let neuves = lignes.into_iter().filter(|k| carnet.visible(*k) && mien.insert(carnet::cle(n, carnet, *k))).count();
        // Le premier mot du carnet se signale ; ensuite, il se remplit sans rien dire.
        if avant == 0 && neuves > 0 {
            self.tell(id, &dit("Votre carnet de route prend ses premières notes. Ouvrez un carnet, ou tapez /carnet.", &[]), shared::proto::chat::INFO);
        }
    }

    /// Ouvre le carnet de route du pays (voir `carnet::ouvert`) : le client l'ecrit dans sa langue.
    pub(crate) fn ouvrir_le_carnet(&mut self, id: u32) {
        // Sur la Terre, celui du pays ou l'on est.
        let ici = self.clients.get(&id).filter(|_| shared::terre::globe(self.dim)).and_then(|c| self.ici_de(c.pos.into()).pays);
        self.ouvrir_le_carnet_de(id, ici.unwrap_or(self.dim));
    }

    /// Celui d'un pays donne : le carnet de Suisse se relit partout.
    pub(crate) fn ouvrir_le_carnet_de(&mut self, id: u32, pays: shared::terre::Terre) {
        let Some(qui) = self.compte_de(id) else { return };
        let Some((n, carnet)) = carnet::ouvert(pays) else { return };
        let mien = self.vie.carnets.get(&qui).cloned().unwrap_or_default();
        let lignes: Vec<u16> = (0..carnet.lignes.len()).filter(|k| carnet.visible(*k) && mien.contains(&carnet::cle(n, carnet, *k))).map(|k| k as u16).collect();
        if let Some(c) = self.clients.get(&id) {
            c.send(ServerMsg::Carnet { pays: n.terre, lignes });
        }
    }
}
