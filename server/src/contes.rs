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

/// Une quete : son nom, ce qu'elle demande, ce qu'elle compte, combien, et le temps qu'elle laisse (ticks ; 0 : tout).
struct Defi {
    nom: &'static str,
    quoi: &'static str,
    compte: u8,
    but: u32,
    temps: u64,
}

const DEFIS: [Defi; 6] = [
    Defi { nom: "Contre la machine", quoi: "percez 120 blocs de roche en cinq minutes", compte: ROCHE, but: 120, temps: 6000 },
    Defi { nom: "Le bûcheron géant", quoi: "abattez 64 troncs de séquoia, de douglas ou de pin", compte: TRONC, but: 64, temps: 0 },
    Defi { nom: "Des pommiers partout", quoi: "plantez 10 pousses de pommier", compte: POMMIER, but: 10, temps: 0 },
    Defi { nom: "Plus têtu qu'un mustang", quoi: "domptez 2 montures sauvages", compte: DOMPTE, but: 2, temps: 0 },
    Defi { nom: "Deux arbres", quoi: "plantez un cornouiller au Japon et un cerisier en Amérique", compte: 255, but: 3, temps: 0 },
    Defi { nom: "Le cadeau", quoi: "portez le plan du télégraphe à un forgeron du Japon", compte: 255, but: 1, temps: 0 },
];

/// Les quatre recits. La derniere phrase lance le defi.
const RECITS: [&[&str]; 4] = [
    &[
        "« John Henry était né un marteau à la main. C'est ce que disait sa mère, et elle avait mal aux bras rien que d'en parler. »",
        "« Un homme noir, libre, le plus fort du chemin de fer. Quand il frappait, on remettait sa montre à l'heure trois vallées plus loin. »",
        "« Un jour, la compagnie apporte une foreuse à vapeur. Le contremaître dit : plus besoin d'hommes. John Henry dit : on verra. »",
        "« Du lever au coucher, la machine d'un côté, lui de l'autre. La montagne en a perdu une dent. »",
        "« Il a gagné. Et il s'est couché là, le marteau contre lui, fatigué pour toujours. Les trains passent encore dans son tunnel. »",
        "« Et toi ? La machine perce cent vingt blocs en cinq minutes. Tu fais mieux ? »",
    ],
    &[
        "« Paul Bunyan ? Il a fallu cinq cigognes pour le livrer. Il se peignait la barbe avec un pin. »",
        "« Son bœuf Babe était bleu, parce que cet hiver-là, la neige aussi était bleue. Ses pas ont fait les dix mille lacs. »",
        "« Le matin, il faisait ses crêpes sur une poêle si grande qu'on la graissait en patins, un jambon sous chaque pied. »",
        "« Il a coupé le Dakota en une semaine. Le lundi, il avait un peu mal à la tête. »",
        "« Il fait moins froid depuis, mais les arbres ont gardé la peur : écoutez-les craquer. »",
        "« Soixante-quatre troncs de géants, et je dirai ton nom après le sien. »",
    ],
    &[
        "« Johnny Appleseed marchait pieds nus, une casserole sur la tête, un sac de pépins sur l'épaule. »",
        "« Celui-là a vraiment vécu : il s'appelait John Chapman, il venait du Massachusetts. »",
        "« Il plantait, il faisait une barrière, il repartait. Dix ans après, quelqu'un ouvrait sa porte sur un verger. »",
        "« On dit qu'il a éteint son feu une nuit, parce que les moustiques s'y brûlaient. »",
        "« Ses pommes étaient aigres comme tout. On en faisait du cidre, et personne ne s'en est plaint. »",
        "« Dix pommiers. Pas pour toi : pour celui qui passera. »",
    ],
    &[
        "« Pecos Bill est tombé du chariot à un an. Les coyotes l'ont élevé. Il a cru longtemps qu'il en était un. »",
        "« Son fouet était un serpent à sonnette. Vivant, oui. Ils s'entendaient bien. »",
        "« Une année de sécheresse, il a pris une tornade au lasso et l'a chevauchée jusqu'à ce qu'elle pleure. »",
        "« Ça a fait le golfe de Californie. Enfin, c'est ce qu'il a dit, et qui allait le contredire ? »",
        "« Son cheval s'appelait Faiseur-de-veuves. Personne d'autre n'est resté dessus assez longtemps pour le raconter. »",
        "« Deux montures sauvages, à toi tout seul, et je te compte parmi les siens. »",
    ],
];

/// Un recit en cours : qui raconte, ou, lequel, la phrase suivante et quand.
pub(crate) struct Recit {
    pub conteur: u32,
    pub feu: Vec3,
    pub conte: usize,
    pub ligne: usize,
    pub quand: u64,
}

/// Le temps de dire une phrase (ticks).
const PHRASE: u64 = 90;
/// L'etiquette de Manzo.
const MANZO: &str = "manzo";

impl Server {
    /// Le temps du monde, en ticks depuis le premier matin.
    fn instant(&self) -> u64 {
        self.day * 24_000 + self.heure_du_jour() as u64
    }

    pub(crate) fn tick_contes(&mut self) {
        if self.tick % 20 == 13 {
            if self.commune().is_some_and(|c| c.veillees) {
                for a in self.ambiances.clone() {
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
                self.vie.veillees.insert(a.cle.clone(), Pose { jour: self.day, rect: [p[0], p[2], p[0], p[2]], y: p[1], blocs: vec![bloc] });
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
        let jour = self.day;
        if self.vie.contes.get(&a.cle) == Some(&jour) || self.recits.iter().any(|r| r.conteur == id) {
            return;
        }
        let la = self.mobs.iter().any(|m| m.id == id && m.pos.distance(feu) < 5.0);
        let public = self.presents().iter().any(|x| x.1.distance(feu) < 8.0);
        if la && public {
            self.vie.contes.insert(a.cle.clone(), jour);
            let conte = (shared::util::hash(a.place.x as i32, 0xC047, a.place.z as i32, 1) as u64 + jour) as usize % RECITS.len();
            self.recits.push(Recit { conteur: id, feu, conte, ligne: 0, quand: self.tick + 20 });
        }
    }

    /// La phrase suivante de chaque recit, a ceux qui sont autour du feu.
    fn raconter(&mut self) {
        let mut l = std::mem::take(&mut self.recits);
        l.retain_mut(|r| {
            if self.tick < r.quand {
                return true;
            }
            let public: Vec<u32> = self.presents().into_iter().filter(|x| x.1.distance(r.feu) < 14.0).map(|x| x.0).collect();
            if public.is_empty() || !self.mobs.iter().any(|m| m.id == r.conteur && m.hp > 0.0) {
                return false;
            }
            let Some(phrase) = RECITS[r.conte].get(r.ligne) else {
                let d = &DEFIS[r.conte];
                for id in public {
                    if self.quete_de(id, r.conte as u8).is_some_and(|q| q.fini) {
                        continue;
                    }
                    self.tell(id, &dit("Défi « {} » : {}.", &[d.nom, d.quoi]), shared::proto::chat::INFO);
                    self.tell(id, &shared::texte::event(shared::texte::EV_RUN, &format!("/quete accepter {}", r.conte + 1), &dit("[ Relever le défi ]", &[])), shared::proto::chat::INFO);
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

    fn commencer(&mut self, id: u32, k: u8) {
        let (Some(qui), maintenant) = (self.compte_de(id), self.instant()) else { return };
        let d = &DEFIS[k as usize];
        self.vie.quetes.entry(qui).or_default().insert(k, Quete { fait: 0, fin: if d.temps > 0 { maintenant + d.temps } else { 0 }, fini: false });
        self.tell(id, &dit("Quête commencée : {} ({}).", &[d.nom, d.quoi]), shared::proto::chat::INFO);
    }

    /// `/quete` : ou l'on en est ; `/quete accepter n` : releve un defi.
    pub(crate) fn cmd_quete(&mut self, id: u32, args: &[&str]) -> Result<String, String> {
        match args {
            ["accepter" | "accept", n] => {
                let k = n.parse::<usize>().ok().and_then(|n| n.checked_sub(1)).filter(|k| *k < RECITS.len()).ok_or_else(|| dit("Cette quête n'existe pas.", &[]))?;
                if self.quete_de(id, k as u8).is_some_and(|q| q.fini) {
                    return Err(dit("Vous avez déjà fini cette quête.", &[]));
                }
                self.commencer(id, k as u8);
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
        for (k, q) in l.iter_mut().filter(|(k, q)| !q.fini && DEFIS[(**k as usize).min(5)].compte == quoi) {
            q.fait += n;
            avance.push((*k, q.fait));
        }
        for (k, fait) in avance {
            let d = &DEFIS[k as usize];
            if fait >= d.but {
                self.finir(id, k);
            } else if fait % (d.but / 8).max(1) == 0 {
                self.info(id, &dit("{} : {} sur {}", &[d.nom, &fait.to_string(), &d.but.to_string()]));
            }
        }
    }

    fn finir(&mut self, id: u32, k: u8) {
        let Some(qui) = self.compte_de(id) else { return };
        if let Some(q) = self.vie.quetes.entry(qui).or_default().get_mut(&k) {
            q.fini = true;
        }
        let d = &DEFIS[k as usize];
        self.tell(id, &dit("Quête finie : {} !", &[d.nom]), shared::proto::chat::INFO);
        for st in [Stack::new(ap::DOLLAR, 12), Stack::new(ap::TARTE_PECANS, 2)] {
            self.give(id, st);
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
                self.tell(id, &dit("La machine a gagné cette fois. Revenez écouter le conteur pour la défier encore.", &[]), shared::proto::chat::INFO);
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
        let pont = shared::terre::nation(self.dim).and_then(|n| n.pont);
        let part = match e {
            w::CORNOUILLER if self.dim == shared::terre::JAPON => AU_JAPON,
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
        let Some((_, sorte)) = shared::terre::nation(self.dim).and_then(|n| n.pont) else { return };
        let seed = self.world.graine();
        for a in self.ambiances.clone() {
            if self.vie.manzos.contains(&a.cle) {
                continue;
            }
            let (x, z) = (a.place.x as i32, a.place.z as i32);
            let port = shared::villages::villes(seed, x, z, x, z).into_iter().any(|v| cle(self.dim, &v) == a.cle && v.sorte.mot() == sorte);
            if !port {
                continue;
            }
            let corps = shared::terre::sol(self.dim).map_or(mk::VILLAGER, |s| s.habitant);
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
        if self.dim != shared::terre::JAPON || !forgeron || self.quete_de(id, CADEAU).is_none_or(|q| q.fini) {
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
                let mut trouve: Vec<usize> = c.inv.iter().chain(c.armor.iter()).chain([&c.offhand]).flatten().filter_map(|s| (carnet.de_la_chose)(s.id)).collect();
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
        let Some(qui) = self.compte_de(id) else { return };
        // Sur la Terre, celui du pays ou l'on est.
        let ici = self.clients.get(&id).filter(|_| shared::terre::globe(self.dim)).and_then(|c| {
            let (la, lo) = shared::planete::globe::latlon_de(c.pos[0], c.pos[2]);
            shared::planete::faune::pays(la, lo)
        });
        let Some((n, carnet)) = carnet::ouvert(ici.unwrap_or(self.dim)) else { return };
        let mien = self.vie.carnets.get(&qui).cloned().unwrap_or_default();
        let lignes: Vec<u16> = (0..carnet.lignes.len()).filter(|k| carnet.visible(*k) && mien.contains(&carnet::cle(n, carnet, *k))).map(|k| k as u16).collect();
        if let Some(c) = self.clients.get(&id) {
            c.send(ServerMsg::Carnet { pays: n.terre, lignes });
        }
    }
}
