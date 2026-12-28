//! Les vraies especes, comme betes du jeu (docs/plan-terre/11-tout-sur-terre.md). Chaque animal de l'atlas (`vivant`) a son
//! numero : `DEBUT` et sa cle dans GBIF, qui ne change pas. Son corps vient de sa famille : un des corps d'ici (`Forme`),
//! ou celui d'une bete que le jeu a deja (`Comme`). Sa taille et ses teintes viennent de `FAMILLES`, ou de `ROBES` pour
//! les plus connues ; ailleurs, elles sont supposees d'apres la famille.
use super::faune::{self as f, Naissance};
use super::vivant::{self, atlas, Lieu};
use crate::betes::Bete;
use crate::blocks::{self, B};
use crate::items;
use crate::mobs::{self as mk, Espece};
use crate::registre::PAYS;
use crate::usa::{betes as us, faune::Caractere, faune::Niveau, faune::CALME};
use crate::woods;
use std::collections::HashMap;
use std::sync::{Arc, OnceLock, RwLock};

/// Le numero de l'espece que GBIF nomme 0 : apres toutes les creatures des pays.
pub const DEBUT: Espece = PAYS + 0x100_0000;

/// Le bec d'un oiseau.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Bec {
    Court,
    Fin,
    Long,
    Croc,
    Plat,
    Gros,
    Enorme,
}

/// Les corps des especes ; les longueurs sont en parts du corps.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Forme {
    Oiseau { bec: Bec, patte: f32, cou: f32, queue: f32 },
    /// Un petit quadrupede.
    Petit { oreille: f32, queue: f32, touffe: bool, museau: f32 },
    ChauveSouris,
    Lezard,
    Serpent,
    Tortue,
    Grenouille,
    Salamandre,
    /// Sa longueur et sa hauteur.
    Poisson(f32, f32),
    Requin,
    Raie,
    Papillon,
    Libellule,
    Coleoptere,
    Mouche,
    Fourmi,
    Criquet,
    Araignee,
    Scorpion,
    Crabe,
    Crevette,
    Escargot,
    Limace,
    Coquille,
    Meduse,
    Etoile,
    Oursin,
    Ver,
    MillePattes,
    /// Le corps d'une bete du jeu.
    Comme(Espece),
}
use Bec::*;
use Forme::*;

/// Ou vit une espece, et quand on la voit.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Vie {
    Sol,
    /// Elle nage, dans l'eau douce ou en mer.
    Eau,
    Poisson,
    Jour,
    Nuit,
}

/// Une couleur : dos, ventre, marque.
pub type Robe = [u32; 3];

/// Une famille : son corps, sa taille, ou elle vit, ses teintes.
#[derive(Clone, Copy)]
pub struct Famille {
    pub forme: Forme,
    pub taille: f32,
    pub vie: Vie,
    pub robes: &'static [Robe],
}

const fn o(bec: Bec, patte: f32, cou: f32, queue: f32) -> Forme {
    Oiseau { bec, patte, cou, queue }
}
const fn q(oreille: f32, queue: f32, touffe: bool, museau: f32) -> Forme {
    Petit { oreille, queue, touffe, museau }
}

const BRUNS: &[Robe] = &[[0x8A6A4A, 0xD8C8AC, 0x5A4230], [0x9C7C5A, 0xE4DAC4, 0x6E5238], [0x766452, 0xC8BCA8, 0x4A3C30], [0xA08C72, 0xEAE0CC, 0x705C46]];
const GRIS: &[Robe] = &[[0x7C8288, 0xE0E2E0, 0x3C4046], [0x8E949A, 0xF0F0EC, 0x54585E], [0x646A72, 0xC8CCCC, 0x2E3238]];
const SOMBRES: &[Robe] = &[[0x2A2A30, 0x3C3C44, 0x16161A], [0x34302E, 0x4E4844, 0x1C1A18], [0x26303C, 0x44505C, 0x141A20]];
const VIFS: &[Robe] = &[[0xD8A41E, 0xF4DC5A, 0x2A2620], [0xC03A2A, 0xE88058, 0x3A2420], [0x2E7CC0, 0xF0E8D0, 0x1C3050], [0x3C9450, 0xE8D85A, 0x204028], [0xE07A28, 0xF6E2B0, 0x30303A], [0x28A0A0, 0xF2EEDC, 0x1E3C40]];
const VERTS: &[Robe] = &[[0x4C8C3A, 0xC8D88A, 0x2A5226], [0x6A9C42, 0xE4E6A8, 0x8A3A2A], [0x3A7A56, 0xB8D0A0, 0xC8B040], [0x7A8A48, 0xD8D8B0, 0x4A5630]];
const FAUVES: &[Robe] = &[[0xB8803E, 0xF0E0C0, 0x6A4422], [0xA86838, 0xE8D0AC, 0x54341E], [0xC89858, 0xF6ECD4, 0x7A5834]];
const ARGENT: &[Robe] = &[[0x6A7E8E, 0xE4E8E8, 0x4A5A68], [0x7E8A6A, 0xE8E6CC, 0x5C6648], [0x5A6A74, 0xD4DCDE, 0xA85A3A], [0x8A7A54, 0xEEE4C4, 0x5E5238]];
const RECIF: &[Robe] = &[[0xF0B020, 0xFAE890, 0x2A2A38], [0x2A6AC8, 0xF0D040, 0x16264A], [0xE8622A, 0xF8F0E8, 0x2A2224], [0x8A4AA8, 0xF0C848, 0x3A2450], [0x2EA8A0, 0xE8F0D0, 0xD84A6A], [0xD84848, 0xF8D8C8, 0x5A1E24]];
const PAPILLONS: &[Robe] = &[[0xD87A28, 0xF0C060, 0x2A2220], [0x3C6CC0, 0x9CC0E8, 0x1E2438], [0xF0E8D0, 0xFAF6EA, 0x4A4640], [0xE8C83A, 0xF6EC9A, 0x3A3428], [0x6A4A34, 0xC89A6A, 0x2C201A], [0xB83A30, 0xE8905A, 0x26201E], [0x4A8A5A, 0xB8D8A0, 0x20301E]];
const NOCTURNES: &[Robe] = &[[0x8A7A66, 0xC8BAA4, 0x4C4236], [0x6A6058, 0xA89C90, 0x383230], [0xB09A78, 0xE0D4BC, 0x6E5C44], [0x7E8272, 0xBCC0AE, 0x464A3E], [0xD8D0C0, 0xF0ECE2, 0x8A8070]];
const INSECTES: &[Robe] = &[[0x2A2A2E, 0x44444A, 0x6A5A3A], [0x5A3A22, 0x7E5A3A, 0x2E1E14], [0x2E5A3A, 0x4C8658, 0x1A2E20], [0x3A4A7A, 0x5C70A8, 0x1E2640], [0x8A4A22, 0xB87A44, 0x3C2414]];
const RAYES: &[Robe] = &[[0xD8A028, 0xF0CC60, 0x2A241E], [0x8A6A3A, 0xC8A468, 0x3A2C1E], [0x3A3430, 0x6A5C50, 0xC8B088]];
const COQUILLES: &[Robe] = &[[0xC8A878, 0xD8C8B4, 0x7A5A3C], [0x8A6A4A, 0xB8A48C, 0x54402C], [0xE4D4B4, 0xC4B49C, 0xA07850], [0x5E5648, 0x8C8274, 0x38332A]];
const MARINS: &[Robe] = &[[0xD85A38, 0xF0B090, 0x7A2A1E], [0xC87A3A, 0xF0D0A0, 0x6E3E1E], [0x8A3A5A, 0xD8A0B0, 0x4C1E32], [0x4A6A8A, 0xB8CCD8, 0x26384C], [0xE0A03A, 0xF6E0AC, 0x7E5418]];
const BLANCS: &[Robe] = &[[0xF0F0EC, 0xFAFAF6, 0x8A9098], [0x9AA4AC, 0xFAFAF8, 0x26282C], [0x5E6468, 0xF6F6F2, 0x26282C]];
const TIEN: &[Robe] = &[];

const fn fa(forme: Forme, taille: f32, vie: Vie, robes: &'static [Robe]) -> Famille {
    Famille { forme, taille, vie, robes }
}
use Vie::*;

/// Les familles, et ce que devient chacune.
static FAMILLES: &[(&str, Famille)] = &[
    // Les mammiferes.
    ("Cricetidae Muridae Heteromyidae Nesomyidae Echimyidae Calomyscidae Octodontidae Ctenomyidae Geomyidae Spalacidae Bathyergidae Platacanthomyidae Capromyidae", fa(q(0.35, 0.9, false, 0.5), 0.62, Sol, BRUNS)),
    ("Dipodidae Zapodidae Macroscelididae", fa(q(0.7, 1.4, false, 0.8), 0.65, Sol, FAUVES)),
    ("Gliridae Sciuridae Tupaiidae Anomaluridae Petauridae Burramyidae Ptilocercidae", fa(q(0.4, 1.2, true, 0.4), 0.85, Sol, FAUVES)),
    ("Soricidae Talpidae Tenrecidae Chrysochloridae Caenolestidae Solenodontidae", fa(q(0.1, 0.5, false, 1.0), 0.55, Sol, SOMBRES)),
    ("Erinaceidae", fa(Comme(f::HERISSON), 0.9, Sol, TIEN)),
    ("Leporidae Ochotonidae", fa(q(1.5, 0.12, true, 0.3), 1.15, Sol, BRUNS)),
    ("Mustelidae Herpestidae Viverridae Eupleridae Mephitidae Dasyuridae Peramelidae Didelphidae Prionodontidae Procyonidae Ailuridae Nandiniidae", fa(q(0.35, 1.0, true, 0.8), 1.3, Sol, FAUVES)),
    ("Caviidae Dasyproctidae Cuniculidae Chinchillidae Hystricidae Erethizontidae Procaviidae Thryonomyidae Ctenodactylidae Myocastoridae Potoroidae Aplodontiidae Phalangeridae Pseudocheiridae Lepilemuridae", fa(q(0.4, 0.2, false, 0.5), 1.5, Sol, BRUNS)),
    ("Castoridae", fa(Comme(us::CASTOR), 1.0, Eau, TIEN)),
    ("Vespertilionidae Phyllostomidae Pteropodidae Molossidae Rhinolophidae Hipposideridae Emballonuridae Miniopteridae Mormoopidae Nycteridae Natalidae Rhinonycteridae Megadermatidae Rhinopomatidae Thyropteridae Noctilionidae Furipteridae Mystacinidae Craseonycteridae Cistugidae Myzopodidae", fa(ChauveSouris, 1.0, Nuit, BRUNS)),
    ("Bovidae Antilocapridae", fa(Comme(f::GAZELLE), 1.1, Sol, FAUVES)),
    ("Cervidae Moschidae Tragulidae", fa(Comme(f::AXIS), 0.95, Sol, FAUVES)),
    ("Suidae Tayassuidae", fa(Comme(f::PHACOCHERE), 0.9, Sol, SOMBRES)),
    ("Felidae", fa(Comme(f::LEOPARD), 0.75, Sol, FAUVES)),
    ("Canidae", fa(Comme(f::LYCAON), 0.9, Sol, FAUVES)),
    ("Ursidae", fa(Comme(f::OURS_A_LUNETTES), 1.0, Sol, SOMBRES)),
    ("Hyaenidae", fa(Comme(f::HYENE), 0.95, Sol, BRUNS)),
    ("Equidae", fa(Comme(f::ONAGRE), 1.0, Sol, FAUVES)),
    ("Camelidae", fa(Comme(f::GUANACO), 1.0, Sol, FAUVES)),
    ("Rhinocerotidae", fa(Comme(f::RHINOCEROS), 0.95, Sol, GRIS)),
    ("Tapiridae", fa(Comme(f::TAPIR), 1.0, Sol, SOMBRES)),
    ("Elephantidae", fa(Comme(f::ELEPHANT), 0.9, Sol, GRIS)),
    ("Giraffidae", fa(Comme(f::GIRAFE), 1.0, Sol, FAUVES)),
    ("Macropodidae", fa(Comme(f::KANGOUROU), 0.7, Sol, FAUVES)),
    ("Vombatidae", fa(Comme(f::WOMBAT), 1.0, Sol, BRUNS)),
    ("Tachyglossidae", fa(Comme(f::ECHIDNE), 1.0, Sol, TIEN)),
    ("Cercopithecidae Hominidae Hylobatidae", fa(Comme(f::MACAQUE), 1.0, Sol, BRUNS)),
    ("Lemuridae Indriidae Galagidae Lorisidae Cheirogaleidae Callitrichidae Aotidae Tarsiidae Daubentoniidae Cebidae Pitheciidae", fa(Comme(f::MAKI), 0.8, Sol, BRUNS)),
    ("Atelidae", fa(Comme(f::SINGE_HURLEUR), 1.0, Sol, SOMBRES)),
    ("Dasypodidae Chlamyphoridae Manidae", fa(Comme(us::TATOU), 1.0, Sol, BRUNS)),
    ("Myrmecophagidae Cyclopedidae Orycteropodidae", fa(Comme(f::TAMANOIR), 0.7, Sol, BRUNS)),
    ("Megalonychidae Bradypodidae Choloepodidae", fa(Comme(f::PARESSEUX), 1.0, Sol, TIEN)),
    ("Phocidae Otariidae Odobenidae", fa(Comme(f::PHOQUE), 1.0, Eau, GRIS)),
    ("Delphinidae Phocoenidae Pontoporiidae Iniidae Platanistidae Lipotidae", fa(Comme(f::BOTO), 1.0, Eau, GRIS)),
    ("Hyperoodontidae Ziphiidae Kogiidae Physeteridae", fa(Comme(f::NARVAL), 1.3, Eau, GRIS)),
    ("Balaenopteridae Balaenidae Eschrichtiidae Neobalaenidae", fa(Comme(f::BALEINE_BLEUE), 0.7, Eau, GRIS)),
    ("Dugongidae Trichechidae", fa(Comme(f::DUGONG), 1.0, Eau, GRIS)),
    ("Hippopotamidae", fa(Comme(f::HIPPOPOTAME), 0.8, Eau, GRIS)),
    // Les oiseaux qui marchent.
    ("Phasianidae Odontophoridae Tinamidae Megapodiidae Numididae Turnicidae Cracidae Mesitornithidae Pedionomidae Opisthocomidae Pteroclididae Thinocoridae Menuridae", fa(o(Court, 0.5, 0.35, 0.8), 1.35, Sol, BRUNS)),
    ("Rallidae Heliornithidae Sarothruridae Jacanidae Rostratulidae Psophiidae Aramidae Eurypygidae", fa(o(Court, 0.9, 0.3, 0.3), 1.0, Sol, SOMBRES)),
    ("Scolopacidae Charadriidae Haematopodidae Recurvirostridae Burhinidae Glareolidae Dromadidae Ibidorhynchidae Pluvianidae Pluvianellidae Chionidae", fa(o(Long, 1.1, 0.35, 0.3), 0.95, Sol, BRUNS)),
    ("Ardeidae Ciconiidae Gruidae Threskiornithidae Scopidae Otididae Cariamidae Phoenicopteridae Balaenicipitidae", fa(o(Long, 2.0, 1.8, 0.35), 1.8, Sol, GRIS)),
    ("Struthionidae Rheidae Dromaiidae Casuariidae", fa(Comme(f::NANDOU), 1.0, Sol, BRUNS)),
    ("Apterygidae", fa(Comme(f::KIWI), 1.0, Sol, TIEN)),
    ("Spheniscidae", fa(Comme(f::MANCHOT_DU_CAP), 1.0, Sol, TIEN)),
    // Ceux qui nagent.
    ("Anatidae Anseranatidae Anhimidae", fa(o(Plat, 0.3, 0.7, 0.35), 1.7, Eau, &[[0x7A6248, 0xC8B89A, 0x2E6A48], [0x5E564E, 0xB0A898, 0x3A3632], [0xE8E6E0, 0xF6F4EE, 0x26282C], [0x8A5A38, 0xE0D4C0, 0x2C3E5C]])),
    ("Podicipedidae Gaviidae Phalacrocoracidae Anhingidae", fa(o(Fin, 0.25, 1.1, 0.3), 1.5, Eau, SOMBRES)),
    ("Pelecanidae", fa(o(Enorme, 0.3, 1.3, 0.3), 2.2, Eau, BLANCS)),
    // Ceux de la mer.
    ("Laridae Stercorariidae Procellariidae Hydrobatidae Oceanitidae Sulidae Phaethontidae Pelecanoididae Alcidae Diomedeidae Fregatidae", fa(o(Croc, 0.3, 0.3, 0.4), 1.5, Jour, BLANCS)),
    // La nuit.
    ("Strigidae Tytonidae", fa(o(Croc, 0.25, 0.0, 0.4), 1.5, Nuit, BRUNS)),
    ("Caprimulgidae Podargidae Nyctibiidae Aegothelidae Steatornithidae", fa(o(Court, 0.12, 0.0, 0.9), 1.2, Nuit, BRUNS)),
    // Les rapaces.
    ("Accipitridae Falconidae Pandionidae Cathartidae Sagittariidae", fa(o(Croc, 0.4, 0.2, 0.7), 1.9, Jour, BRUNS)),
    // Les autres.
    ("Psittacidae Psittaculidae Cacatuidae Strigopidae", fa(o(Gros, 0.2, 0.1, 1.0), 1.15, Jour, VERTS)),
    ("Columbidae", fa(o(Fin, 0.25, 0.2, 0.7), 1.2, Jour, GRIS)),
    ("Trochilidae", fa(Comme(us::COLIBRI), 1.0, Jour, VERTS)),
    ("Picidae Sittidae Certhiidae Dendrocolaptidae Climacteridae Indicatoridae", fa(o(Fin, 0.2, 0.05, 0.6), 1.0, Jour, &[[0x26262A, 0xEEEAE0, 0xC02A22], [0x5C8A3C, 0xD8D8A8, 0xC03028], [0x6E7A86, 0xE0B88A, 0x26282C]])),
    ("Alcedinidae Meropidae Coraciidae Momotidae Galbulidae Todidae Brachypteraciidae Trogonidae", fa(o(Long, 0.12, 0.05, 0.6), 1.05, Jour, &[[0x1E7CB4, 0xE07A30, 0xF4F0E4], [0x2E9A6A, 0xE8C040, 0x1E3A44], [0x3A8AC8, 0xA85A34, 0x20384C]])),
    ("Ramphastidae Bucerotidae Bucorvidae Capitonidae Lybiidae Megalaimidae Semnornithidae", fa(o(Enorme, 0.2, 0.1, 0.8), 1.5, Jour, &[[0x222226, 0xF0E070, 0xE07028], [0x3A8A3C, 0xD8D86A, 0xC8342A], [0x26262A, 0xF2EEE4, 0xD8A030]])),
    ("Upupidae Phoeniculidae", fa(o(Long, 0.2, 0.1, 0.7), 1.1, Jour, &[[0xD89A60, 0xE8B484, 0x26242A]])),
    ("Apodidae Hirundinidae Hemiprocnidae Artamidae", fa(o(Court, 0.08, 0.0, 0.8), 0.8, Jour, &[[0x24304C, 0xF0E8DC, 0xA04428], [0x38322E, 0x5C5248, 0x24201E], [0x3A4C6A, 0xF4F2EC, 0x222C40]])),
    ("Corvidae Dicruridae Cracticidae Corcoracidae", fa(o(Gros, 0.35, 0.05, 0.7), 1.6, Jour, SOMBRES)),
    ("Cuculidae Musophagidae Coliidae Paradisaeidae Ptilonorhynchidae", fa(o(Court, 0.25, 0.1, 1.3), 1.3, Jour, GRIS)),
    ("Turdidae Sturnidae Mimidae Oriolidae Icteridae Cotingidae", fa(o(Fin, 0.35, 0.05, 0.6), 1.05, Jour, SOMBRES)),
    ("Paridae Remizidae Aegithalidae Regulidae Parulidae Zosteropidae Vireonidae Phylloscopidae", fa(o(Court, 0.25, 0.0, 0.5), 0.65, Jour, &[[0x5A7C4A, 0xF0D85A, 0x2A2C34], [0x6A8054, 0xEEE8B4, 0x3A4630], [0x4C7098, 0xF2E070, 0x26344C]])),
    ("Fringillidae Emberizidae Passeridae Estrildidae Ploceidae Cardinalidae Passerellidae Viduidae Calcariidae Thraupidae", fa(o(Gros, 0.25, 0.0, 0.5), 0.75, Jour, &[[0x8C6844, 0xD8C8AC, 0x3A3028], [0xA0522E, 0xE8B890, 0x4A5A6A], [0xD0A828, 0xF2E27A, 0x302C24], [0x9A7A54, 0xE6DCC6, 0xB03A2C]])),
    ("Nectariniidae Meliphagidae Dicaeidae Promeropidae", fa(o(Long, 0.2, 0.0, 0.5), 0.65, Jour, VIFS)),
    // Les reptiles et les amphibiens.
    ("Colubridae Elapidae Viperidae Typhlopidae Leptotyphlopidae Lamprophiidae Pseudoxyrhophiidae Boidae Psammophiidae Atractaspididae Uropeltidae Homalopsidae Pythonidae Pareidae Amphisbaenidae Pygopodidae Tropidophiidae Xenodermidae Prosymnidae Anomalepididae Dibamidae Gerrhopilidae Cylindrophiidae Natricidae Dipsadidae", fa(Serpent, 1.0, Sol, &[[0x6A6A3A, 0xD0CCA0, 0x3A3A20], [0x8A6A44, 0xD8C8A4, 0x4C3622], [0x3A3A3C, 0x9A9890, 0xC8B848], [0x9A4A30, 0xE8D0B0, 0x2A2220], [0x4A7A3E, 0xD0DCA0, 0x28442A]])),
    ("Testudinidae Emydidae Geoemydidae Kinosternidae Trionychidae Chelidae Pelomedusidae Podocnemididae Chelydridae Platysternidae", fa(Tortue, 1.0, Sol, VERTS)),
    ("Cheloniidae Dermochelyidae Carettochelyidae", fa(Tortue, 1.9, Eau, VERTS)),
    ("Crocodylidae Alligatoridae Gavialidae", fa(Comme(f::CROCODILE), 0.95, Eau, SOMBRES)),
    ("Varanidae", fa(Comme(f::DRAGON_DE_KOMODO), 0.6, Sol, SOMBRES)),
    ("Iguanidae Corytophanidae Hoplocercidae", fa(Comme(f::IGUANE_VERT), 0.9, Sol, VERTS)),
    ("Chamaeleonidae", fa(Comme(f::CAMELEON), 0.8, Sol, VERTS)),
    ("Helodermatidae", fa(Comme(f::MONSTRE_DE_GILA), 1.0, Sol, TIEN)),
    ("Plethodontidae Salamandridae Hynobiidae Ambystomatidae Caeciliidae Ichthyophiidae Proteidae Cryptobranchidae Rhyacotritonidae Sirenidae Amphiumidae Siphonopidae Dermophiidae Indotyphlidae Herpelidae Rhinatrematidae Typhlonectidae", fa(Salamandre, 1.0, Sol, &[[0x2A2A2C, 0x3A3A3C, 0xE8C030], [0x7A4A30, 0xC89A74, 0x4A2A1C], [0x4C4440, 0xE07A3A, 0x2A2624]])),
    ("Dendrobatidae Aromobatidae Mantellidae", fa(Grenouille, 0.6, Sol, &[[0x2A6AC8, 0x1E2A40, 0x16161C], [0xF0B820, 0x26241E, 0x1C1A18], [0xC8342A, 0x26304C, 0x1C1A20], [0x3AA05A, 0x22281E, 0x16181A]])),
    ("Bufonidae Pelobatidae Scaphiopodidae Megophryidae Brevicipitidae Microhylidae", fa(Grenouille, 1.0, Sol, BRUNS)),
    // Les poissons.
    ("Anguillidae Muraenidae Congridae Ophichthidae Synbranchidae Petromyzontidae Mastacembelidae Clariidae Lotidae Zoarcidae Pholidae Stichaeidae Trichiuridae Belonidae Fistulariidae Syngnathidae", fa(Forme::Poisson(1.9, 0.5), 1.0, Vie::Poisson, ARGENT)),
    ("Chaetodontidae Pomacanthidae Pomacentridae Acanthuridae Balistidae Monacanthidae Ostraciidae Tetraodontidae Diodontidae Zanclidae Siganidae Cichlidae Ephippidae Molidae Caproidae Zeidae", fa(Forme::Poisson(0.75, 1.5), 1.0, Vie::Poisson, RECIF)),
    ("Labridae Scaridae Serranidae Lutjanidae Haemulidae Mullidae Holocentridae Apogonidae Epinephelidae Anthiadidae Cirrhitidae Blenniidae Gobiidae Scorpaenidae Lethrinidae Priacanthidae", fa(Forme::Poisson(1.0, 1.0), 1.0, Vie::Poisson, RECIF)),
    ("Scombridae Carangidae Sphyraenidae Istiophoridae Xiphiidae Coryphaenidae Rachycentridae Acipenseridae Esocidae Lepisosteidae", fa(Forme::Poisson(1.5, 0.85), 1.9, Vie::Poisson, ARGENT)),
    ("Salmonidae Gadidae Merlucciidae Percichthyidae Moronidae Percidae Centrarchidae Siluridae Ictaluridae Pangasiidae Cyprinidae Catostomidae Sciaenidae Sparidae", fa(Forme::Poisson(1.15, 1.0), 1.4, Vie::Poisson, ARGENT)),
    ("Pleuronectidae Paralichthyidae Bothidae Soleidae Cynoglossidae Scophthalmidae Rajidae Dasyatidae Myliobatidae Torpedinidae Arhynchobatidae Rhinobatidae Narcinidae Urotrygonidae Potamotrygonidae Gymnuridae Urolophidae Pristidae Aetobatidae", fa(Raie, 1.0, Vie::Eau, BRUNS)),
    // Les insectes.
    ("Nymphalidae Lycaenidae Hesperiidae Pieridae Papilionidae Riodinidae Uraniidae", fa(Papillon, 1.0, Jour, PAPILLONS)),
    ("Geometridae Noctuidae Erebidae Crambidae Tortricidae Gelechiidae Notodontidae Pyralidae Nolidae Lasiocampidae Limacodidae Gracillariidae Drepanidae Pterophoridae Tineidae Oecophoridae Depressariidae Elachistidae Coleophoridae Zygaenidae Sesiidae Cossidae Psychidae Plutellidae Nepticulidae Adelidae Hepialidae Yponomeutidae Choreutidae Autostichidae Blastobasidae Cosmopterigidae Momphidae Euteliidae Bombycidae Megalopygidae Hydropsychidae Leptoceridae Limnephilidae Hydroptilidae Philopotamidae Rhyacophilidae Polycentropodidae", fa(Papillon, 0.75, Nuit, NOCTURNES)),
    ("Saturniidae Sphingidae", fa(Papillon, 1.5, Nuit, NOCTURNES)),
    ("Libellulidae Coenagrionidae Aeshnidae Gomphidae Platycnemididae Lestidae Calopterygidae Corduliidae Cordulegastridae Macromiidae Platystictidae Megapodagrionidae Argiolestidae Euphaeidae Chlorocyphidae Petaluridae Isostictidae Myrmeleontidae Ascalaphidae Mantispidae Baetidae Heptageniidae Ephemeridae Leptophlebiidae Perlidae Chrysopidae Tipulidae Limoniidae", fa(Libellule, 1.0, Jour, &[[0xC83A2A, 0xE87A5A, 0xD8E0E0], [0x2E74C0, 0x7CB0E0, 0xD8E4EA], [0x3E8A44, 0xA8C860, 0xDCE4DC], [0xD8A830, 0x3A342A, 0xE4E0D0]])),
    ("Apidae Megachilidae Halictidae Crabronidae Andrenidae Colletidae Vespidae Eumenidae Sphecidae Pompilidae Ichneumonidae Braconidae Melittidae Chrysididae Mutillidae Scoliidae Tiphiidae Tenthredinidae Siricidae Argidae Bembicidae Philanthidae Psenidae Pemphredonidae Scelionidae Chalcididae Pteromalidae Eulophidae Encyrtidae Cynipidae Syrphidae", fa(Mouche, 1.0, Jour, RAYES)),
    ("Culicidae Chironomidae Tephritidae Tabanidae Muscidae Psychodidae Phoridae Asilidae Drosophilidae Ceratopogonidae Simuliidae Tachinidae Dolichopodidae Agromyzidae Calliphoridae Sciaridae Mycetophilidae Bombyliidae Stratiomyidae Sarcophagidae Empididae Hybotidae Chloropidae Ephydridae Anthomyiidae Cecidomyiidae Lauxaniidae Sepsidae Conopidae Rhagionidae Bibionidae Platystomatidae Ulidiidae", fa(Mouche, 0.8, Jour, INSECTES)),
    ("Formicidae Termitidae Rhinotermitidae Kalotermitidae Staphylinidae Entomobryidae Isotomidae Hypogastruridae", fa(Fourmi, 1.0, Sol, INSECTES)),
    ("Acrididae Tettigoniidae Gryllidae Pyrgomorphidae Tetrigidae Mantidae Phasmatidae Lonchodidae Blattidae Ectobiidae Blaberidae Rhaphidophoridae Trigonidiidae Pamphagidae Romaleidae Anostostomatidae Eremiaphilidae Hymenopodidae Cicadidae", fa(Criquet, 1.0, Sol, &[[0x5C8A34, 0xB8C87A, 0x34501E], [0x8A7044, 0xC8B488, 0x504026], [0x7A9A4A, 0xD8D8A0, 0x9A4A34]])),
    ("Coccinellidae", fa(Coleoptere, 0.8, Sol, &[[0xD03020, 0x2A2224, 0x1C181A], [0xE8A020, 0x2A2420, 0x1C1A18]])),
    ("Dytiscidae Hydrophilidae Gyrinidae Haliplidae Noteridae Elmidae Corixidae Notonectidae Belostomatidae Nepidae Gerridae", fa(Coleoptere, 0.9, Eau, INSECTES)),
    // Les arachnides.
    ("Buthidae Scorpionidae Vaejovidae Bothriuridae Hormuridae Diplocentridae Chactidae Euscorpiidae Hadruridae Iuridae Caraboctonidae Superstitioniidae Chaerilidae", fa(Scorpion, 1.0, Sol, &[[0x2A2624, 0x4A423C, 0x16140F], [0xC8A050, 0xE4CC8C, 0x7A5A28], [0x7A4A2A, 0xB08050, 0x3E2414]])),
    ("Theraphosidae Barychelidae Idiopidae Actinopodidae Atracidae Dipluridae Ctenidae Sparassidae", fa(Araignee, 1.6, Sol, BRUNS)),
    // Les crustaces et les mollusques.
    ("Armadillidiidae Porcellionidae Oniscidae Philosciidae Trachelipodidae Armadillidae Agnaridae Trichoniscidae Ligiidae", fa(Coleoptere, 0.7, Sol, GRIS)),
    ("Portunidae Cancridae Xanthidae Ocypodidae Grapsidae Sesarmidae Varunidae Majidae Epialtidae Inachidae Oregoniidae Pilumnidae Panopeidae Leucosiidae Calappidae Gecarcinidae Potamidae Potamonautidae Gecarcinucidae Pseudothelphusidae Trichodactylidae Paguridae Diogenidae Coenobitidae Porcellanidae Lithodidae Plagusiidae Dromiidae Carcinidae Polybiidae Percnidae", fa(Crabe, 1.0, Eau, MARINS)),
    ("Octopodidae Loliginidae Ommastrephidae Sepiidae Enteroctopodidae Sepiolidae Onychoteuthidae Eledonidae Nautilidae Argonautidae", fa(Comme(f::PIEUVRE), 0.9, Eau, MARINS)),
    ("Limacidae Arionidae Agriolimacidae Milacidae Ariolimacidae Philomycidae Veronicellidae", fa(Limace, 1.0, Sol, BRUNS)),
    ("Chromodorididae Facelinidae Discodorididae Polyceridae Aplysiidae Phyllidiidae Dendrodorididae Flabellinidae Aeolidiidae Plakobranchidae Goniodorididae Onchidorididae Tritoniidae Dorididae Coryphellidae", fa(Limace, 1.1, Eau, RECIF)),
    ("Unionidae Veneridae Pectinidae Mytilidae Tellinidae Cardiidae Arcidae Mactridae Lucinidae Ostreidae Carditidae Sphaeriidae Nuculidae Psammobiidae Semelidae Limidae Donacidae Cyrenidae Dreissenidae Pinnidae Pteriidae Spondylidae Anomiidae Myidae Margaritiferidae Solenidae Pharidae Hiatellidae Pholadidae Chamidae", fa(Coquille, 1.0, Eau, COQUILLES)),
    ("Clausiliidae Charopidae Polygyridae Helicidae Camaenidae Gastrodontidae Hygromiidae Achatinidae Xanthonychidae Geomitridae Enidae Punctidae Oxychilidae Succineidae Vertiginidae Vitrinidae Bulimulidae Rhytididae Streptaxidae Discidae Helicarionidae Pupillidae Orthalicidae Valloniidae Chondrinidae Cochlicopidae Euconulidae Pristilomatidae Ellobiidae Urocoptidae Spiraxidae Ariophantidae Cerionidae Partulidae Helminthoglyptidae Bradybaenidae Pomatiidae Cyclophoridae Diplommatinidae Helicinidae Lauriidae Haplotrematidae Subulinidae Amastridae Ferussaciidae Trissexodontidae Elonidae", fa(Escargot, 1.0, Sol, COQUILLES)),
];

/// Les especes que l'on reconnait a leurs couleurs (nom savant ; dos, ventre, marque).
static ROBES: &[(&str, Robe)] = &[
    ("Erithacus rubecula", [0x7A6A4C, 0xE07A34, 0xEAE4D8]), ("Cyanistes caeruleus", [0x4A86C0, 0xF0DC58, 0xF4F4F0]), ("Parus major", [0x5C7A4A, 0xF0D84C, 0x1E2024]),
    ("Carduelis carduelis", [0xA87C4C, 0xF0E8DC, 0xC82A24]), ("Pyrrhula pyrrhula", [0x808890, 0xE06050, 0x1C1C20]), ("Fringilla coelebs", [0x8A5C48, 0xD8907A, 0x6A84A0]),
    ("Passer domesticus", [0x8A5C38, 0xC8C0B4, 0x2A2420]), ("Turdus merula", [0x1E1E22, 0x26262A, 0xF0A020]), ("Turdus migratorius", [0x5C5A58, 0xD8602E, 0x2A2A2C]),
    ("Sturnus vulgaris", [0x2A3040, 0x3C3448, 0xE8D8A0]), ("Corvus corax", [0x1C1C22, 0x24242C, 0x121216]), ("Corvus corone", [0x1E1E24, 0x26262C, 0x141418]), ("Corvus cornix", [0x9A9C9E, 0xA4A6A8, 0x1C1C20]),
    ("Pica pica", [0x1E2630, 0xF4F4F0, 0x2A5A6A]), ("Garrulus glandarius", [0xB8906E, 0xD8BC9C, 0x3A78C0]), ("Cyanocitta cristata", [0x4A7CC8, 0xE8ECEE, 0x1E2434]),
    ("Cardinalis cardinalis", [0xC82A22, 0xD8402E, 0x1E1A1C]), ("Spinus tristis", [0xF0D020, 0xF4E058, 0x1E1C1C]), ("Sialia sialis", [0x3A6CC0, 0xD0703C, 0xF2F0EA]), ("Icterus galbula", [0x1E1C1E, 0xF09020, 0xF0F0E8]),
    ("Alcedo atthis", [0x1E8AC0, 0xE07C30, 0xF4F0E6]), ("Upupa epops", [0xE0A070, 0xE8B48C, 0x1E1C20]), ("Merops apiaster", [0xA85028, 0x3AA0A8, 0xF0D038]), ("Hirundo rustica", [0x1E2C54, 0xF0E4D4, 0xA03824]),
    ("Dendrocopos major", [0x1E1E22, 0xF0ECE0, 0xD02A24]), ("Picus viridis", [0x6A9440, 0xD0D8A0, 0xD02C28]), ("Motacilla alba", [0x8A9098, 0xF6F6F4, 0x1C1C20]), ("Oriolus oriolus", [0xF0C820, 0xF4D840, 0x1C1A1C]),
    ("Ardea cinerea", [0x8A98A4, 0xF0F0EE, 0x22262C]), ("Ardea alba", [0xFAFAF8, 0xFFFFFF, 0xE8B030]), ("Egretta garzetta", [0xFAFAF8, 0xFFFFFF, 0x26262A]), ("Ardea herodias", [0x6E8090, 0xD8D8D4, 0x24282E]), ("Bubulcus ibis", [0xF8F4EA, 0xFFFFFF, 0xE8B070]),
    ("Anas platyrhynchos", [0x8A8278, 0xB8B0A4, 0x1E6A44]), ("Cygnus olor", [0xFAFAF8, 0xFFFFFF, 0xE07828]), ("Cygnus atratus", [0x222226, 0x2C2C30, 0xD0302A]), ("Branta canadensis", [0x6A5846, 0xC8B8A0, 0x1C1C20]), ("Aix galericulata", [0xC06A2C, 0xF0E8D8, 0x2A5A7A]), ("Aix sponsa", [0x2A5A4A, 0xF0ECE0, 0x8A3A2A]), ("Tadorna tadorna", [0xF4F2EC, 0xFFFFFF, 0xB8602C]), ("Alopochen aegyptiaca", [0x9A7450, 0xD8C8AC, 0x6A3A24]),
    ("Fulica atra", [0x26262C, 0x303036, 0xF4F4F0]), ("Gallinula chloropus", [0x33302E, 0x3C444E, 0xD02A24]), ("Phasianus colchicus", [0xA85A2A, 0xC07838, 0x1E5A44]), ("Pavo cristatus", [0x1E5AA8, 0x2A78B8, 0x3A9A5A]), ("Gallus gallus", [0xB04A20, 0xD88A30, 0x1E4A3A]),
    ("Columba livia", [0x7A8490, 0x8E98A4, 0x3A6A54]), ("Columba palumbus", [0x8A94A0, 0xC8A0A0, 0xF4F4F0]), ("Streptopelia decaocto", [0xC8B8A4, 0xD8CCBC, 0x26262A]), ("Tyto alba", [0xD8A860, 0xFAF6EC, 0x8A6A44]),
    ("Psittacula krameri", [0x6AB040, 0xA8D060, 0xC82A30]), ("Melopsittacus undulatus", [0x6AB83A, 0x8AD048, 0xF0E050]), ("Trichoglossus moluccanus", [0x3A9A3C, 0xE86A24, 0x2A4AB0]), ("Eolophus roseicapilla", [0xA8A8AC, 0xE07A90, 0xF0C8D0]), ("Ara ararauna", [0x2A7AC8, 0xF0B820, 0x26282A]),
    ("Haliaeetus leucocephalus", [0x4A3628, 0x54402E, 0xF8F6F0]), ("Falco tinnunculus", [0xA8663A, 0xE8D0A8, 0x7A8490]), ("Falco peregrinus", [0x4A5664, 0xE8E4DA, 0x22262E]), ("Buteo buteo", [0x5E4632, 0xC8B090, 0x3A2A1E]), ("Milvus milvus", [0xA04E28, 0xB86838, 0xD0D0CC]),
    ("Chroicocephalus ridibundus", [0xB0B8C0, 0xFAFAF8, 0x4A2E24]), ("Sterna hirundo", [0xB0BAC4, 0xFAFAF8, 0x1C1C20]), ("Haematopus ostralegus", [0x1E1E22, 0xF8F8F4, 0xE85A20]), ("Vanellus vanellus", [0x2E5A48, 0xF6F6F2, 0x1C1C22]), ("Himantopus himantopus", [0x1E1E24, 0xFAFAF8, 0xE06A7A]),
    ("Phoenicopterus roseus", [0xF4C0C4, 0xF8D4D4, 0xD84058]), ("Ciconia ciconia", [0xF8F8F4, 0xFFFFFF, 0x1E1E22]), ("Grus grus", [0x8A9298, 0xA0A8AC, 0x1E1E22]), ("Threskiornis molucca", [0xF4F0E6, 0xFAF8F0, 0x1C1C20]), ("Eudocimus ruber", [0xE03A28, 0xE85038, 0x26262A]),
    ("Sciurus vulgaris", [0xB05A2A, 0xF4ECE0, 0x8A3E1C]), ("Sciurus carolinensis", [0x8A867E, 0xF0EEE8, 0xA08A6A]), ("Tamias striatus", [0xA8703E, 0xF0E4D0, 0x2A221E]), ("Oryctolagus cuniculus", [0x8E7A62, 0xEAE4DA, 0xF6F4F0]), ("Lepus europaeus", [0xA0804E, 0xF0E8D8, 0x26221E]), ("Mustela erminea", [0x9A6238, 0xF6F0E0, 0x1E1A18]), ("Mephitis mephitis", [0x1E1C1E, 0x26242A, 0xF6F6F4]), ("Procyon lotor", [0x7C7468, 0xB0A898, 0x26242A]), ("Meles meles", [0x8A8682, 0x2A2826, 0xF4F2EE]), ("Martes martes", [0x6A4228, 0xF0D890, 0x3A2418]), ("Vulpes vulpes", [0xC8642A, 0xF6F0E6, 0x2A2220]), ("Rattus norvegicus", [0x7A6650, 0xC8C0B4, 0xD8A8A0]), ("Mus musculus", [0x8A7E70, 0xC0B8AC, 0xD8B0A8]),
    ("Aglais io", [0xB03A24, 0xD8602E, 0x3A5AB0]), ("Aglais urticae", [0xE0702A, 0xF0C050, 0x2A2224]), ("Vanessa atalanta", [0x2A2224, 0xE05A24, 0xF4F0EA]), ("Vanessa cardui", [0xE09050, 0xF0C088, 0x2E2624]), ("Gonepteryx rhamni", [0xE8E040, 0xF4F080, 0xE08A30]), ("Pieris rapae", [0xF8F6EC, 0xFFFFFA, 0x3A3A3C]), ("Pieris brassicae", [0xF8F6EC, 0xF4F0C8, 0x26262A]), ("Danaus plexippus", [0xE8781E, 0xF4A040, 0x201C1C]), ("Papilio machaon", [0xF0DC50, 0xF6EA90, 0x24242A]), ("Papilio glaucus", [0xF0D030, 0xF6E470, 0x22201E]), ("Polyommatus icarus", [0x5A80D8, 0xA8C0EC, 0xF4F4F6]), ("Anthocharis cardamines", [0xFAF8F2, 0xFFFFFF, 0xF08A20]), ("Pararge aegeria", [0x6A4E34, 0xE0C890, 0x3A2A1E]), ("Actias luna", [0xA8E0B0, 0xC8F0C8, 0xB06A7A]), ("Junonia coenia", [0x7A5A3E, 0xE08A3A, 0x3A4A90]), ("Phoebis sennae", [0xF0E040, 0xF6F080, 0xC8A030]),
    ("Apis mellifera", [0xC88A30, 0xE0B060, 0x3A2A1C]), ("Bombus terrestris", [0x24201E, 0xF0C830, 0xF6F4EC]), ("Bombus impatiens", [0x24201E, 0xF0DC70, 0x1C1A18]), ("Vespula germanica", [0xF0D020, 0xF4E050, 0x1E1C1A]), ("Vespula vulgaris", [0xF0D020, 0xF4E050, 0x1E1C1A]), ("Xylocopa violacea", [0x1E1E2A, 0x2A2A40, 0x3A3A8A]),
    ("Coccinella septempunctata", [0xD82E1E, 0x201C1E, 0x181618]), ("Harmonia axyridis", [0xE8701E, 0x201C1E, 0x181618]), ("Lucanus cervus", [0x4A2218, 0x241814, 0x1C1210]), ("Popillia japonica", [0x2E7A44, 0xA86030, 0xF0F0E8]), ("Cetonia aurata", [0x3AA04A, 0x7A8A3A, 0xF0F0E8]),
    ("Salamandra salamandra", [0x1E1E20, 0x26262A, 0xF0C820]), ("Hyla arborea", [0x6AB82E, 0xF0EED8, 0x3A2E22]), ("Agalychnis callidryas", [0x4AB83A, 0x3A70D0, 0xE87020]), ("Bufo bufo", [0x7A6244, 0xC8B898, 0xC06A28]), ("Rana temporaria", [0x8A7244, 0xE0D4B0, 0x3A2C1C]), ("Lithobates catesbeianus", [0x6A8A3A, 0xE4E0B0, 0x3A4A24]), ("Notophthalmus viridescens", [0xE8602A, 0xF08A50, 0x8A2A1C]),
    ("Lacerta bilineata", [0x4AA83A, 0xE8E060, 0x2A7AB0]), ("Podarcis muralis", [0x8A7450, 0xE0D0B0, 0x3E3424]), ("Anolis carolinensis", [0x5AB83A, 0xE8ECD8, 0xE06080]), ("Natrix natrix", [0x5A6454, 0xD0D4C4, 0xF0D040]), ("Thamnophis sirtalis", [0x2E3428, 0xC8D0A0, 0xF0E060]), ("Trachemys scripta", [0x3A5230, 0xE8D850, 0xC82E24]), ("Chrysemys picta", [0x34402E, 0xE8C040, 0xC83424]), ("Chelonia mydas", [0x6A6A3E, 0xE8DCA8, 0x3A3A24]),
    ("Amphiprion ocellaris", [0xF08020, 0xF8F8F4, 0x1C1A1C]), ("Amphiprion percula", [0xF07A1C, 0xF8F8F4, 0x1C1A1C]), ("Paracanthurus hepatus", [0x2A5AD8, 0x3A70E0, 0xF0D020]), ("Zebrasoma flavescens", [0xF4D820, 0xF8E040, 0xF8F8F0]), ("Zanclus cornutus", [0xF0E060, 0xF8F6EC, 0x1C1A1E]), ("Pterois volitans", [0xB04A34, 0xF4EAE0, 0x6A2420]), ("Perca fluviatilis", [0x6A7A3A, 0xE4E0B8, 0xE05A28]), ("Oncorhynchus mykiss", [0x7A8A7A, 0xE0E4E0, 0xE07A7A]), ("Salmo trutta", [0x8A6A38, 0xF0D890, 0xC83A28]), ("Cyprinus carpio", [0x8A7034, 0xE0C880, 0x5A4622]), ("Carassius auratus", [0xF07A1E, 0xF8B050, 0xF8E0B0]), ("Esox lucius", [0x6A7A40, 0xE8E4C0, 0xD0C870]), ("Lepomis macrochirus", [0x5A7060, 0xE08A3A, 0x26304A]), ("Thalassoma bifasciatum", [0x2A60C0, 0x3AA050, 0xF0E040]),
    ("Araneus diadematus", [0xA86A38, 0xD8B080, 0xF4F0E4]), ("Argiope bruennichi", [0xF0D840, 0xF4F0D8, 0x1E1C1A]), ("Argiope aurantia", [0x1E1C1A, 0xE8E4D8, 0xF0D030]), ("Latrodectus mactans", [0x1A181A, 0x242224, 0xD82420]), ("Cancer pagurus", [0xB05A34, 0xE8C8A0, 0x26201E]), ("Carcinus maenas", [0x4A6A44, 0xD8C890, 0x2E4028]), ("Callinectes sapidus", [0x5A7450, 0xE0DCCC, 0x3A7AC0]), ("Asterias rubens", [0xE07A34, 0xF0C090, 0xF8E8D0]), ("Linckia laevigata", [0x2A5AD0, 0x4A7AE0, 0x7AA0F0]), ("Aurelia aurita", [0xD8DCF0, 0xF0F0FA, 0xB090C8]), ("Cornu aspersum", [0x9A7444, 0xB0A488, 0x54402A]), ("Helix pomatia", [0xD0B484, 0xC8BCA4, 0xA07C50]), ("Cepaea nemoralis", [0xF0D060, 0xB8B0A0, 0x4A3022]),
];

/// Les betes que le jeu a deja a leur nom : genres et especes de `donnees/betes.txt`.
fn propres() -> &'static HashMap<&'static str, Espece> {
    static P: OnceLock<HashMap<&'static str, Espece>> = OnceLock::new();
    P.get_or_init(|| {
        let mut p = HashMap::new();
        for l in include_str!("../../donnees/betes.txt").lines().filter(|l| !l.starts_with('#')) {
            let v: Vec<&str> = l.split(';').collect();
            let Some(e) = crate::commands::mob_du_jeu(v[0]) else { continue };
            for n in v.get(5).into_iter().flat_map(|n| n.split('|')) {
                p.entry(n).or_insert(e);
            }
        }
        p
    })
}

/// La bete du jeu qui porte deja ce nom savant.
pub fn deja(savant: &str) -> Option<Espece> {
    let p = propres();
    p.get(savant).or_else(|| p.get(savant.split(' ').next()?)).copied()
}

/// Les familles d'oursins, et celles des concombres de mer (GBIF, classes Echinoidea et Holothuroidea).
const OURSINS: &str = "Abertellidae Acropeltidae Acrosaleniidae Aeropidae Aeropsidae Anorthopygidae Antillasteridae Apatopygidae Arbaciidae Archaeocidaridae Archiaciidae Aspidodiadematidae Asterostomatidae Astriclypeidae Bothriocidaridae Brissidae Calymnidae Cardiasteridae Carnarechinidae Cassidulidae Catopygids Cidaridae Claviasteridae Clypeasteridae Clypeidae Clypeolampadidae Coenholectypidae Collyritidae Conoclypidae Conulidae Corystusidae Cravenechinidae Ctenocidaridae Dendrasteridae Desorellidae Diadematidae Diplocidaridae Diplopodiidae Disasteridae Discoididae Echinarachniidae Echinidae Echinocoridae Echinocorythidae Echinocystitidae Echinolampadidae Echinometridae Echinoneidae Echinothuriidae Emiratiidae Eoscutellidae Eothuriidae Eupatagidae Eurhodiidae Eurypatagidae Faujasidae Faujasiidae Fibulariidae Fossulasteridae Galeritidae Galeropygidae Gitolampadids Glyphocyphidae Glyphopneustidae Glypticidae Glyptocidaridae Goniophoridae Hemiasteridae Hemicidaridae Hemipneustidae Heterocidaridae Heterodiadematidae Histocidaridae Holasteridae Holectypidae Hyboclypids Hyposaleniidae Kamptosomatidae Laganidae Lenticidaridae Lepidesthidae Lepidocentridae Lissodiadematidae Loveniidae Macropneustidae Maretiidae Megapneustidae Mellitidae Menopygidae Micrasteridae Micropygidae Miocidaridae Monophorasteridae Neoglobatoridae Neolampadidae Nucleolitidae Oligopygidae Orthopsidae Ovulasteridae Palaechinidae Palaeostomatidae Palaeotropidae Paleopneustidae Parasaleniidae Parechinidae Pedinidae Pedinopsidae Pelanechinidae Periasteridae Pericosmidae Phormosomatidae Phymosomatidae Placatenellidae Plesiasteridae Plesiolampadidae Plexechinidae Pliolampadidae Polycidaridae Polydiaematidae Pourtalesiidae Prenasteridae Proterocidaridae Protoscutellidae Pseudholasteridae Pseudodiadematidae Pseudosaleniidae Psychocidaridae Pygasteridae Pygaulidae Pygorhytidae Pygurids Rhabdocidaridae Rotulidae Saleniidae Schizasteridae Scutasteridae Scutellidae Scutellinidae Scutellinoididae Somaliasteridae Spatangidae Stegasteridae Stenonasteridae Stomechinidae Stomopneustidae Strongylocentrotidae Taiwanasteridae Temnopleuridae Tiarechinidae Tithoniidae Togocyamids Toxasteridae Toxopneustidae Triadocidaridae Trigonocidaridae Triplacidiids Urechinidae Zeuglopleuridae";
const CONCOMBRES: &str = "Achistridae Calcancoridae Calclamnidae Caudinidae Chiridotidae Chiridotitidae Cucumariidae Cucumellidae Deimatidae Elpidiidae Eupyrgidae Exlinellidae Gephyrothuriidae Heterothyonidae Holothuriidae Laetmogonidae Mesothuriidae Molpadiidae Molpadiodemidae Monilipsolidae Myriotrochidae Palaeocucumariidae Palaeolaetmogonidae Paracucumidae Pelagothuriidae Phyllophoridae Placothuriidae Priscopedatidae Protocaudinidae Pseudostichopodidae Psolidae Psychropotidae Rhopalodinidae Schlumbergeritidae Sclerodactylidae Spinitidae Stichopitidae Stichopodidae Synallactidae Synaptidae Synaptitidae Vaneyellidae Ypsilothuriidae";

/// La famille d'une espece ; a defaut, le corps le plus courant de son groupe. Rien : elle ne bouge pas.
fn famille(groupe: usize, nom: &str) -> Option<Famille> {
    static F: OnceLock<HashMap<&'static str, Famille>> = OnceLock::new();
    let f = F.get_or_init(|| FAMILLES.iter().flat_map(|(l, x)| l.split(' ').map(move |n| (n, *x))).collect());
    if let Some(x) = f.get(nom) {
        return Some(*x);
    }
    Some(match vivant::GROUPES[groupe] {
        "Mammifères" => fa(q(0.4, 0.7, false, 0.6), 0.9, Sol, BRUNS),
        "Oiseaux" => fa(o(Fin, 0.28, 0.0, 0.5), 0.7, Jour, BRUNS),
        "Reptiles" => fa(Lezard, 1.0, Sol, BRUNS),
        "Amphibiens" => fa(Grenouille, 0.8, Sol, VERTS),
        "Poissons" => fa(Forme::Poisson(1.1, 0.9), 0.9, Vie::Poisson, ARGENT),
        "Requins et raies" => fa(Requin, 1.0, Eau, GRIS),
        "Insectes" => fa(Coleoptere, 1.0, Sol, INSECTES),
        "Araignées et scorpions" => fa(Araignee, 1.0, Sol, BRUNS),
        "Crustacés" => fa(Crevette, 1.0, Eau, MARINS),
        "Mollusques" => fa(Escargot, 1.0, Eau, COQUILLES),
        "Méduses et coraux" if matches!(nom, "Ulmaridae" | "Pelagiidae" | "Atollidae" | "Alatinidae" | "Carukiidae" | "Chiropsalmidae" | "Tamoyidae" | "Nausithoidae" | "Periphyllidae" | "Tripedaliidae" | "Phacellophoridae" | "Lobonemidae" | "Drymonematidae" | "Linuchidae" | "Cyaneidae" | "Rhizostomatidae" | "Mastigiidae" | "Cassiopeidae" | "Catostylidae" | "Carybdeidae" | "Chirodropidae" | "Physaliidae" | "Velellidae" | "Porpitidae" | "Aequoreidae" | "Cepheidae" | "Lychnorhizidae" | "Stomolophidae" | "Geryoniidae" | "Rhopalonematidae") => fa(Meduse, 1.0, Eau, &[[0xD8DCF0, 0xF0F0FA, 0xB090C8], [0xE08A6A, 0xF4D0B8, 0x9A4A3A], [0x6A8AD8, 0xC0D0F4, 0x3A4A90]]),
        "Étoiles de mer et oursins" if OURSINS.split(' ').any(|p| p == nom) => fa(Oursin, 1.0, Eau, &[[0x4A2A5A, 0x2E1A3A, 0x6A4A7A], [0x26222A, 0x1A181C, 0x3A3440], [0x7A3A3A, 0x4A2024, 0xA06058]]),
        "Étoiles de mer et oursins" if CONCOMBRES.split(' ').any(|p| p == nom) => fa(Ver, 2.0, Eau, SOMBRES),
        "Étoiles de mer et oursins" => fa(Etoile, 1.0, Eau, MARINS),
        // Les vers de terre et les planaires des forets ; les autres sont de la mer.
        "Vers" if ["Lumbric", "Megascolec", "Glossoscolec", "Acanthodril", "Enchytraeid", "Moniligastr", "Geoplanid", "Hormogastr", "Eudrilid"].iter().any(|p| nom.starts_with(p)) => fa(Ver, 1.0, Sol, &[[0xB4705E, 0xD09480, 0xC88A6A], [0x8A5048, 0xB88070, 0xA86A58]]),
        "Vers" => fa(Ver, 1.1, Eau, MARINS),
        "Mille-pattes" => fa(MillePattes, 1.0, Sol, &[[0x8A4A22, 0xC88A4A, 0xE0A040], [0x2E2826, 0x4A403A, 0xA84A28], [0x6A4A30, 0xA07A50, 0x3A2A1E]]),
        _ => return None,
    })
}

/// Une espece du monde, avec tout ce que le jeu en fait.
pub struct Sauvage {
    pub rang: vivant::Espece,
    pub famille: Famille,
    pub robe: Option<Robe>,
    pub bete: Bete,
    /// La meme, comme une creature de mod (`betes::def`).
    pub(crate) def: OnceLock<crate::mods::MobDef>,
}

/// Le numero d'une espece de l'atlas.
pub fn numero(rang: vivant::Espece) -> Espece {
    DEBUT + atlas().cle(rang)
}

/// Demi-largeur et hauteur d'un corps, a la taille 1.
fn mesure(f: Forme) -> (f64, f64) {
    match f {
        Oiseau { patte, cou, .. } => (0.16, 0.3 + 0.2 * patte as f64 + 0.16 * cou as f64),
        Petit { .. } => (0.2, 0.34),
        ChauveSouris => (0.18, 0.3),
        Lezard | Salamandre => (0.16, 0.18),
        Serpent => (0.25, 0.2),
        Tortue => (0.28, 0.3),
        Grenouille => (0.14, 0.24),
        Forme::Poisson(l, h) => (0.12 + 0.08 * l as f64, 0.16 + 0.14 * h as f64),
        Requin => (0.55, 0.7),
        Raie => (0.4, 0.25),
        Papillon | Libellule | Mouche => (0.12, 0.2),
        Fourmi | Coleoptere | Criquet => (0.12, 0.14),
        Araignee | Scorpion => (0.18, 0.18),
        Crabe | Crevette => (0.18, 0.2),
        Escargot | Limace | Coquille => (0.14, 0.2),
        Meduse => (0.25, 0.55),
        Etoile | Oursin => (0.2, 0.18),
        Ver | MillePattes => (0.12, 0.1),
        Comme(e) => crate::betes::fiche(e).map_or((0.4, 1.0), |b| b.taille),
    }
}

fn faire(rang: vivant::Espece) -> Option<Sauvage> {
    let a = atlas();
    let (x, groupe) = (a.fiche(rang), a.groupe(rang));
    let mut famille = famille(groupe, x.famille)?;
    if let Some(e) = deja(x.savant) {
        famille = Famille { forme: Comme(e), taille: 1.0, robes: TIEN, ..famille };
    }
    let k = famille.taille as f64;
    let (l, h) = mesure(famille.forme);
    let n = x.savant.bytes().fold(0u32, |a, b| a.wrapping_mul(31).wrapping_add(b as u32));
    let robe = ROBES.iter().find(|r| r.0 == x.savant).map(|r| r.1).or_else(|| (!famille.robes.is_empty()).then(|| famille.robes[(n >> 3) as usize % famille.robes.len()]));
    let (mot, nom): (&'static str, &'static str) = (String::leak(x.savant.to_lowercase().replace(' ', "_")), String::leak(x.nom(0).to_string()));
    let taille = (l * k, h * k);
    let bete = match famille.forme {
        Comme(e) if crate::betes::fiche(e).is_some() => {
            let b = crate::betes::fiche(e)?;
            Bete { mot, nom, base: b.base, hp: (b.hp * k).max(1.0).round(), degats: b.degats, pas: b.pas, taille, butin: b.butin, mange: b.mange }
        }
        // Une bete du Japon, qui n'a pas de fiche.
        Comme(e) => Bete { mot, nom, base: mk::base(e), hp: mk::max_hp(e), degats: 0.0, pas: 1.0, taille: mk::size(e), butin: &[], mange: &[] },
        forme => {
            let base = match famille.vie {
                Sol => mk::COW,
                Eau => mk::IRUKA,
                Vie::Poisson => mk::SABA,
                Jour | Nuit => mk::KOMORI,
            };
            let butin: &'static [(items::Id, u8, u8)] = match forme {
                Oiseau { .. } => &[(items::FEATHER, 0, 2)],
                Forme::Poisson(..) | Raie | Requin | Crevette | Crabe => &[(items::RAW_FISH, 0, 1)],
                _ => &[],
            };
            let hp = match forme {
                Oiseau { .. } | Petit { .. } => (4.0 * k).max(2.0).round(),
                Requin => 20.0,
                Tortue | Raie => 10.0,
                Serpent | Lezard | Forme::Poisson(..) | Salamandre | Grenouille | ChauveSouris => 4.0,
                _ => 1.0,
            };
            let pas = match forme {
                Tortue | Escargot | Limace | Coquille | Etoile | Oursin | Ver => 0.15,
                Salamandre | Coleoptere | Fourmi | Scorpion | MillePattes => 0.45,
                Serpent | Lezard | Grenouille | Araignee | Criquet => 0.7,
                _ => 1.0,
            };
            let mange: &'static [items::Id] = match forme {
                Oiseau { .. } => &[items::SEEDS],
                Petit { .. } => &[items::APPLE],
                _ => &[],
            };
            Bete { mot, nom, base, hp, degats: 0.0, pas, taille, butin, mange }
        }
    };
    Some(Sauvage { rang, famille, robe, bete, def: OnceLock::new() })
}

/// L'espece que porte ce numero, si c'en est une et qu'elle bouge. Chacune se prepare une fois.
pub fn de(e: Espece) -> Option<&'static Sauvage> {
    static S: RwLock<Option<HashMap<Espece, Option<&'static Sauvage>>>> = RwLock::new(None);
    let cle = e.checked_sub(DEBUT)?;
    if let Some(s) = S.read().ok()?.as_ref().and_then(|t| t.get(&e)) {
        return *s;
    }
    let s = atlas().de_cle(cle).and_then(faire).map(|s| &*Box::leak(Box::new(s)));
    // Un numero qui n'est a personne n'est pas garde : la table ne grandit que des especes vraies.
    if s.is_some() {
        S.write().ok()?.get_or_insert_with(HashMap::new).insert(e, s);
    }
    s
}

/// La bete dont une espece a le corps et les gestes ; les autres sont elles-memes.
#[inline]
pub fn corps(e: Espece) -> Espece {
    if e < DEBUT {
        return e;
    }
    match de(e).map(|s| s.famille.forme) {
        Some(Comme(x)) => x,
        _ => e,
    }
}

/// L'espece de ce nom savant (« passer_domesticus » ou « Passer domesticus »).
pub fn du_nom(mot: &str) -> Option<Espece> {
    let mot = mot.replace('_', " ").to_lowercase();
    if !mot.contains(' ') {
        return None;
    }
    let a = atlas();
    let r = (0..a.combien() as u32).find(|k| a.fiche(*k).savant.eq_ignore_ascii_case(&mot))?;
    let e = numero(r);
    de(e).map(|_| e)
}

fn vie(e: Espece, v: Vie) -> bool {
    e >= DEBUT && de(e).is_some_and(|s| s.famille.vie == v)
}

/// Celles d'ici qui volent, qui nagent, qui sont des poissons ; `corps` a deja repondu pour celles du jeu.
pub fn volante(e: Espece) -> bool {
    vie(e, Jour) || vie(e, Nuit)
}

pub fn nageuse(e: Espece) -> bool {
    vie(e, Eau)
}

pub fn poisson(e: Espece) -> bool {
    vie(e, Vie::Poisson)
}

pub fn caractere(e: Espece) -> Option<Caractere> {
    let s = de(e)?;
    let fuit = |fuite| Caractere { fuite, ..CALME };
    Some(match s.famille.forme {
        Oiseau { bec: Plat | Enorme | Fin, .. } if s.famille.vie == Eau => Caractere { allure: (1.8, 1.0), rive: 0.3, niveau: Niveau::Surface, ..CALME },
        Oiseau { .. } => fuit(6.0),
        Petit { .. } => fuit(6.0),
        Lezard | Serpent | Grenouille => fuit(4.0),
        Tortue if s.famille.vie == Eau => Caractere { allure: (1.8, 0.4), rive: 0.1, niveau: Niveau::Entre, ..CALME },
        Requin => Caractere { allure: (3.4, 0.0), rive: 0.0, niveau: Niveau::Entre, loin: 18, ..CALME },
        Raie => Caractere { allure: (1.6, 0.0), rive: 0.0, niveau: Niveau::Fond, ..CALME },
        Meduse => Caractere { allure: (0.5, 0.0), rive: 0.0, niveau: Niveau::Entre, loin: 5, ..CALME },
        Crabe | Crevette => Caractere { allure: (1.0, 0.7), fond: true, rive: 0.2, niveau: Niveau::Fond, loin: 6, ..CALME },
        Escargot | Limace | Coquille | Etoile | Oursin | Ver => Caractere { allure: (0.12, 0.0), fond: true, rive: 0.0, niveau: Niveau::Fond, loin: 2, ..CALME },
        Coleoptere => Caractere { allure: (0.8, 0.4), rive: 0.1, niveau: Niveau::Surface, loin: 5, ..CALME },
        _ => CALME,
    })
}

/// A quelle hauteur elle vole.
pub fn vol(e: Espece) -> f64 {
    match de(e).map(|s| s.famille.forme) {
        Some(Papillon | Libellule | Mouche) => 1.6,
        Some(Oiseau { bec: Croc, .. }) => 16.0,
        Some(Oiseau { .. }) => 6.0,
        _ => 5.0,
    }
}

/// Les poissons d'eau douce : dans un lac, ceux-la seulement.
const DOUCES: &str = "Cyprinidae Leuciscidae Danionidae Xenocyprididae Gobionidae Acheilognathidae Nemacheilidae Cobitidae Balitoridae Botiidae Catostomidae Salmonidae Percidae Esocidae Cichlidae Characidae Serrasalmidae Siluridae Ictaluridae Centrarchidae Poeciliidae Loricariidae Callichthyidae Heptapteridae Pimelodidae Anostomidae Curimatidae Anguillidae Acipenseridae Lepisosteidae Amiidae Fundulidae Goodeidae Melanotaeniidae Percichthyidae Galaxiidae Osphronemidae Channidae Clariidae Bagridae Mochokidae Alestidae Mormyridae Umbridae Hiodontidae Percopsidae Aphredoderidae Nothobranchiidae Rivulidae Synbranchidae Mastacembelidae Erythrinidae Gasteropelecidae Lebiasinidae Osteoglossidae Potamotrygonidae Unionidae Margaritiferidae Dreissenidae Sphaeriidae Cyrenidae Planorbidae Lymnaeidae Physidae Viviparidae Ampullariidae Pleuroceridae Thiaridae Hydrobiidae Bithyniidae Valvatidae Semisulcospiridae Cambaridae Astacidae Parastacidae Palaemonidae Atyidae Gammaridae Asellidae Potamidae Potamonautidae Gecarcinucidae Pseudothelphusidae Trichodactylidae Dytiscidae Hydrophilidae Gyrinidae Haliplidae Noteridae Elmidae Corixidae Notonectidae Belostomatidae Nepidae Gerridae Anatidae Podicipedidae Gaviidae Phalacrocoracidae Anhingidae Pelecanidae Castoridae Hippopotamidae Crocodylidae Alligatoridae Gavialidae";

/// Ce qui peut naitre a un endroit, sans les betes que le jeu y fait deja naitre a leur nom. `mer` : l'eau d'un ocean.
pub fn naissances(lat: f64, lon: f64, v: Vie, mer: bool) -> Arc<Vec<Naissance>> {
    type Garde = HashMap<(Lieu, Vie, bool), Arc<Vec<Naissance>>>;
    static G: RwLock<Option<Garde>> = RwLock::new(None);
    let l = if mer { vivant::carre(lat, lon) } else { vivant::lieu(lat, lon) };
    if let Some(n) = G.read().ok().and_then(|g| g.as_ref()?.get(&(l, v, mer)).cloned()) {
        return n;
    }
    static D: OnceLock<std::collections::HashSet<&'static str>> = OnceLock::new();
    let douces = D.get_or_init(|| DOUCES.split(' ').collect());
    let a = atlas();
    let mut n = Vec::new();
    for (_, liste) in a.du_lieu(l) {
        // Les plus vues d'abord ; soixante par groupe suffisent, les autres restent dans l'encyclopedie.
        let mut k = 0;
        for x in liste {
            let c = a.fiche(*x);
            if k >= 60 {
                break;
            }
            if famille(a.groupe(*x), c.famille).is_none_or(|f| f.vie != v) || deja(c.savant).is_some() || !mer && matches!(v, Eau | Vie::Poisson) && !douces.contains(c.famille) {
                continue;
            }
            let banc = if v == Vie::Poisson { (2, 5) } else { (1, 2) };
            n.push((numero(*x), 60 / (k + 3) + 1, banc.0, banc.1));
            k += 1;
        }
    }
    let n = Arc::new(n);
    if let Ok(mut g) = G.write() {
        g.get_or_insert_with(HashMap::new).insert((l, v, mer), n.clone());
    }
    n
}

/// Les especes qu'une bete du jeu represente (« renne » : Rangifer tarandus).
pub fn du_jeu(e: Espece) -> &'static [vivant::Espece] {
    static D: OnceLock<HashMap<Espece, Vec<vivant::Espece>>> = OnceLock::new();
    D.get_or_init(|| {
        let (a, mut d) = (atlas(), HashMap::<Espece, Vec<vivant::Espece>>::new());
        for g in 0..vivant::PLANTES {
            for r in a.du_groupe(g) {
                if let Some(e) = deja(a.fiche(r).savant) {
                    d.entry(e).or_default().push(r);
                }
            }
        }
        d
    })
    .get(&e)
    .map_or(&[], |v| v)
}

/// L'espece de l'atlas qu'est cette creature, a cet endroit : elle-meme, ou celle d'ici que la bete du jeu represente.
pub fn espece_ici(e: Espece, lat: f64, lon: f64) -> Option<vivant::Espece> {
    if let Some(s) = de(e) {
        return Some(s.rang);
    }
    let v = du_jeu(e);
    atlas().ici(lat, lon).iter().flat_map(|x| &x.1).find(|r| v.contains(r)).or(v.first()).copied()
}

/// Les genres (ou la famille) que represente une plante ou un arbre du jeu : `donnees/genres.txt`.
fn genres(b: B) -> Option<&'static Vec<&'static str>> {
    static G: OnceLock<HashMap<B, Vec<&'static str>>> = OnceLock::new();
    G.get_or_init(|| {
        let mut g = HashMap::<B, Vec<&'static str>>::new();
        for l in include_str!("../../donnees/genres.txt").lines().filter(|l| !l.starts_with('#')) {
            let v: Vec<&str> = l.split(';').collect();
            let blocs = if v[0] == "p" { super::ecoregions::plante(v[1]).into_iter().collect() } else { super::ecoregions::essence(v[1]).map_or(Vec::new(), |e| vec![woods::leaves(e), woods::log(e), woods::sapling(e)]) };
            for b in blocs {
                g.entry(b).or_default().extend(v[2].split(','));
            }
        }
        for b in [blocks::TALLGRASS, blocks::KAYA, blocks::KARE_SUSUKI] {
            g.insert(b, vec!["Poaceae"]);
        }
        g
    })
    .get(&b)
}

/// La vraie plante d'ici que ce bloc represente. Par carres de seize blocs, la meme ; les plus courantes plus souvent.
pub fn plante_ici(b: B, x: i32, z: i32, lat: f64, lon: f64) -> Option<vivant::Espece> {
    let (g, a) = (genres(b)?, atlas());
    let c: Vec<_> = a.especes(lat, lon, vivant::PLANTES).iter().copied().filter(|r| { let f = a.fiche(*r); g.contains(&f.famille) || g.contains(&f.savant.split(' ').next().unwrap_or("")) }).collect();
    let h = crate::util::hash(x >> 4, b as i32, z >> 4, 0x9E3) as f64 / (u32::MAX as f64 + 1.0);
    c.get((h * h * c.len() as f64) as usize).copied()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Chaque espece animee a sa fiche, une taille et un corps ; son numero lui revient.
    #[test]
    fn chaque_espece_devient_une_bete() {
        let a = atlas();
        for r in (0..a.combien() as u32).step_by(61) {
            let e = numero(r);
            assert_eq!(a.de_cle(a.cle(r)), Some(r));
            let Some(s) = de(e) else {
                assert!(a.groupe(r) >= vivant::PLANTES - 3, "{:?}", a.fiche(r));
                continue;
            };
            assert!(s.bete.hp > 0.0 && s.bete.taille.0 > 0.0 && s.bete.taille.1 > 0.0, "{}", s.bete.mot);
            let b = crate::betes::fiche(e).unwrap();
            assert!(std::ptr::eq(b, &s.bete) && crate::mobs::max_hp(e) == b.hp && !crate::fictif::etre(e) && crate::ema::ema(e).is_none());
            assert_eq!(crate::mods::with_mob(e, |d| d.base), Some(b.base));
        }
        assert!(crate::betes::fiche(DEBUT).is_none() && crate::betes::fiche(u32::MAX).is_none());
    }

    #[test]
    fn les_connues_ont_leur_robe_et_leur_corps() {
        for (n, r) in ROBES {
            let Some(e) = du_nom(n) else { continue };
            assert_eq!(de(e).unwrap().robe, Some(*r), "{n}");
        }
        assert!(ROBES.iter().filter(|r| du_nom(r.0).is_some()).count() > ROBES.len() * 9 / 10);
        let merle = du_nom("turdus_merula").unwrap();
        assert_eq!(crate::commands::mob_from("turdus_merula"), Some(merle));
        assert!(crate::usa::faune::volante(merle) && crate::usa::faune::sauvage(merle) && crate::betes::fiche(merle).unwrap().nom == "Merle noir");
        assert_eq!(corps(du_nom("panthera leo").unwrap()), f::LION);
    }

    /// Partout ou l'atlas a des especes, quelque chose nait ; jamais un poisson de mer dans un lac.
    #[test]
    fn des_especes_naissent_partout() {
        for (lat, lon) in [(46.0, 7.7), (48.8, 2.3), (-2.5, 34.8), (35.0, 135.7), (40.7, -74.2), (-3.0, -60.0), (-33.8, 150.5)] {
            for v in [Sol, Jour, Nuit, Eau] {
                assert!(naissances(lat, lon, v, false).len() > 5, "{lat} {lon} {v:?}");
            }
        }
        assert!(naissances(0.0, -30.0, Vie::Poisson, true).len() > 10 && naissances(0.0, -30.0, Eau, true).len() > 10);
    }

    /// La lavande de Provence est une lavande, le saule un saule ; le bouquetin des Alpes est Capra ibex.
    #[test]
    fn les_plantes_du_jeu_sont_celles_d_ici() {
        let a = atlas();
        let nom = |b, lat, lon| plante_ici(b, 5, 9, lat, lon).map(|r| a.fiche(r).savant);
        let essence = super::super::ecoregions::essence;
        for (m, la, lo, g) in [("yanagi", 48.8, 2.3, "Salix "), ("chene_blanc", 40.7, -74.2, "Quercus "), ("epicea", 46.6, 8.0, "Picea ")] {
            assert!(nom(woods::leaves(essence(m).unwrap()), la, lo).is_some_and(|n| n.starts_with(g)), "{m}");
        }
        assert!(nom(super::super::ecoregions::plante("lavande").unwrap(), 43.9, 5.8).is_some_and(|n| n.starts_with("Lavandula ")));
        assert_eq!(a.fiche(plante_ici(blocks::TALLGRASS, 0, 0, 48.8, 2.3).unwrap()).famille, "Poaceae");
        assert_eq!(espece_ici(f::LION, -2.5, 34.8).map(|r| a.fiche(r).savant), Some("Panthera leo"));
    }
}
