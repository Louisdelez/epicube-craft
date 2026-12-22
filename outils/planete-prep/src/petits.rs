// planete-prep petits : les calques d'une seule grille ou d'une seule table (lots D5 et D9).
//
//   geoide.ept     EGM2008 a 2,5 minutes : ecart entre le niveau de la mer et l'ellipsoide WGS84
//   climat.ept     Koppen-Geiger 1991-2020 a 1 km, classes 1 a 30
//   roches.ept     GLiM a 0,5 degre, classes 1 a 16
//   croute.ept     CRUST1.0 : les neuf limites de la croute, l'une sous l'autre, en dizaines de metres
//   prem.csv       le manteau et le noyau
//   glace/         BedMachine : la roche, l'epaisseur de glace et le masque, dans leur grille polaire d'origine
//   lacs.bin       un enregistrement par lac d'HydroLAKES ; lacs-noms.tsv, ceux qui ont un nom
//   sommets.tsv    les sommets de Wikidata que le relief confirme

use crate::analyse::niveaux;
use crate::lacs::Lacs;
use crate::relief::poser;
use crate::shp::projeter;
use crate::tiff::Tiff;
use crate::Dossiers;
use netcdf_reader::NcFile;
use planete_recette as recette;
use rayon::prelude::*;
use std::collections::BTreeMap;

const BLOC: usize = 240;

pub fn lance(d: &Dossiers, args: &[String]) -> Result<(), String> {
    type Etape = (&'static str, fn(&Dossiers) -> Result<(), String>);
    let etapes: [Etape; 7] =
        [("geoide", geoide), ("climat", climat), ("roches", roches), ("interieur", interieur), ("glace", glace), ("lacs", lacs), ("sommets", sommets)];
    for (nom, f) in etapes {
        if args.is_empty() || args.iter().any(|a| a == nom) {
            let t = std::time::Instant::now();
            f(d).map_err(|e| format!("{nom} : {e}"))?;
            println!("{nom} : fait en {:.0?}", t.elapsed());
        }
    }
    Ok(())
}

fn geoide(d: &Dossiers) -> Result<(), String> {
    let b = projeter(&d.travail.join("egm2008/geoids/egm2008-2_5.pgm"))?;
    let (l, h) = (8640usize, 4321usize);
    let debut = b.len() - l * h * 2;
    if !b[..debut].ends_with(b"8640  4321\n65535\n") {
        return Err("en-tete inattendu".into());
    }
    // La valeur du fichier va de 0 a 65535 ; moins 32768, elle tient dans un `i16` et se predit bien.
    let v: Vec<i16> = b[debut..].chunks_exact(2).map(|c| (u16::from_be_bytes([c[0], c[1]]) ^ 0x8000) as i16).collect();
    poser(&d.recette.join("geoide.ept"), &recette::ecrire(&v, l, h, BLOC, 19))
}

fn climat(d: &Dossiers) -> Result<(), String> {
    let t = Tiff::ouvrir(&d.travail.join("koppen/1991_2020/koppen_geiger_0p00833333.tif"))?;
    let im = &t.images[0];
    let (l, h) = (im.largeur, im.hauteur);
    if (l, h, im.bits, im.origine) != (43_200, 21_600, 8, (-180.0, 90.0)) {
        return Err("forme inattendue".into());
    }
    let mut v = vec![0u8; l * h];
    for ty in 0..im.rangees() {
        for tx in 0..im.colonnes() {
            let b = t.tuile(0, tx, ty)?;
            let n = im.tl.min(l - tx * im.tl);
            for y in 0..im.th.min(h - ty * im.th) {
                let a = (ty * im.th + y) * l + tx * im.tl;
                v[a..a + n].copy_from_slice(&b[y * im.tl..y * im.tl + n]);
            }
        }
    }
    if v.iter().any(|&c| c > 30) {
        return Err("classe inconnue".into());
    }
    poser(&d.recette.join("climat.ept"), &recette::ecrire(&v, l, h, BLOC, 19))
}

fn roches(d: &Dossiers) -> Result<(), String> {
    let s = std::fs::read_to_string(d.travail.join("glim/glim_wgs84_0point5deg.txt.asc")).map_err(|e| e.to_string())?;
    let mut lignes = s.lines();
    let tete: Vec<&str> = lignes.by_ref().take(6).collect();
    if !tete[0].ends_with(" 720") || !tete[1].ends_with(" 360") {
        return Err("forme inattendue".into());
    }
    let v: Vec<u8> = lignes
        .flat_map(str::split_whitespace)
        .map(|m| m.parse::<f32>().map(|c| if (1.0..=16.0).contains(&c) { c as u8 } else { 0 }))
        .collect::<Result<_, _>>()
        .map_err(|e| e.to_string())?;
    if v.len() != 720 * 360 {
        return Err(format!("{} cases", v.len()));
    }
    poser(&d.recette.join("roches.ept"), &recette::ecrire(&v, 720, 360, BLOC, 19))
}

fn interieur(d: &Dossiers) -> Result<(), String> {
    let s = std::fs::read_to_string(d.travail.join("crust1/crust1.bnds")).map_err(|e| e.to_string())?;
    // Une ligne par case, neuf limites en kilometres : on range limite par limite.
    let km: Vec<f32> = s.split_whitespace().map(str::parse).collect::<Result<_, _>>().map_err(|e: std::num::ParseFloatError| e.to_string())?;
    if km.len() != 360 * 180 * 9 {
        return Err(format!("CRUST1.0 : {} valeurs", km.len()));
    }
    let v: Vec<i16> = (0..9).flat_map(|c| km.iter().skip(c).step_by(9)).map(|k| (k * 100.0).round() as i16).collect();
    poser(&d.recette.join("croute.ept"), &recette::ecrire(&v, 360, 180 * 9, 180, 19))?;
    let prem = std::fs::read_to_string(d.archive_brut.join("prem/1981/PREM_1s.csv")).map_err(|e| e.to_string())?;
    let tete = "rayon_km,profondeur_km,densite,vpv,vph,vsv,vsh,eta,q_mu,q_kappa\n";
    poser(&d.recette.join("prem.csv"), format!("{tete}{prem}").as_bytes())
}

fn glace(d: &Dossiers) -> Result<(), String> {
    for (nom, f) in [
        ("antarctique", "bedmachine/antarctique-v4/NSIDC-0756_BedMachineAntarctica_19700101-20191001_V04.1.nc"),
        ("groenland", "bedmachine/groenland-v7/BedMachineGreenland-v7.nc"),
    ] {
        let faute = |e: netcdf_reader::Error| format!("{nom} : {e}");
        let n = NcFile::open(d.archive_brut.join(f)).map_err(faute)?;
        let axe = |a: &str| n.read_variable_as_f64(a).map(|v| v.into_raw_vec_and_offset().0).map_err(faute);
        let (x, y) = (axe("x")?, axe("y")?);
        let (l, h) = (x.len(), y.len());
        let pas = x[1] - x[0];
        if y[1] - y[0] != -pas || x[l - 1] - x[0] != pas * (l - 1) as f64 || y[h - 1] - y[0] != -pas * (h - 1) as f64 {
            return Err(format!("{nom} : grille irreguliere"));
        }
        poser(&d.recette.join("glace").join(format!("{nom}.txt")), format!("{} {} {pas}\n", x[0], y[0]).as_bytes())?;
        let ici = |c: &str| d.recette.join("glace").join(format!("{nom}-{c}.ept"));
        for (variable, calque) in [("bed", "roche"), ("thickness", "epaisseur")] {
            let v = n.read_variable::<f32>(variable).map_err(faute)?.into_raw_vec_and_offset().0;
            // -32768 : pas de donnee.
            let v: Vec<i16> = v.par_iter().map(|v| if *v <= -9000.0 || v.is_nan() { i16::MIN } else { (v * 2.0).round().clamp(-32_767.0, 32_767.0) as i16 }).collect();
            poser(&ici(calque), &recette::ecrire(&v, l, h, BLOC, 9))?;
        }
        let m = n.read_variable::<i8>("mask").map_err(faute)?.into_raw_vec_and_offset().0;
        let m: Vec<u8> = m.into_iter().map(|v| v as u8).collect();
        poser(&ici("masque"), &recette::ecrire(&m, l, h, BLOC, 19))?;
        println!("   {nom} : {l} x {h}, pas {pas} m, coin ({}, {})", x[0], y[0]);
    }
    Ok(())
}

fn lacs(d: &Dossiers) -> Result<(), String> {
    let l = Lacs::ouvrir(&d.travail)?;
    let n = niveaux(&d.travail, &l)?;
    let mut b = Vec::with_capacity(l.lacs.len() * recette::LAC);
    let mut noms = String::new();
    for (k, (lac, n)) in l.lacs.iter().zip(&n).enumerate() {
        let niveau = if n.0.is_nan() { lac.altitude } else { n.0 };
        for v in [niveau, lac.profondeur, lac.aire, lac.lat, lac.lon] {
            b.extend_from_slice(&v.to_le_bytes());
        }
        b.extend_from_slice(&(lac.sorte as u32).to_le_bytes());
        if !lac.nom.is_empty() {
            noms += &format!("{}\t{}\n", k + 1, lac.nom);
        }
    }
    poser(&d.recette.join("lacs.bin"), &b)?;
    poser(&d.recette.join("lacs-noms.tsv"), noms.as_bytes())
}

fn sommets(d: &Dossiers) -> Result<(), String> {
    let dossier = d.archive_brut.join("sommets/wikidata");
    let mut vus: BTreeMap<u64, (f64, f64, f64, String)> = BTreeMap::new();
    for f in ["sommets-Q207326.json", "volcans-Q8072.json", "montagnes-Q8502.json"] {
        let s = std::fs::read(dossier.join(f)).map_err(|e| format!("{f} : {e}"))?;
        let j: serde_json::Value = serde_json::from_slice(&s).map_err(|e| format!("{f} : {e}"))?;
        for e in j["results"]["bindings"].as_array().ok_or("reponse inattendue")? {
            let v = |c: &str| e[c]["value"].as_str().unwrap_or("");
            let Some(id) = v("s").rsplit('Q').next().and_then(|i| i.parse().ok()) else { continue };
            let point: Vec<f64> = v("coord").trim_start_matches("Point(").trim_end_matches(')').split(' ').filter_map(|c| c.parse().ok()).collect();
            let (Ok(alt), &[lon, lat]) = (v("alt").parse::<f64>(), &point[..]) else { continue };
            // Une montagne peut avoir plusieurs altitudes : la plus haute est celle du sommet.
            let nom = v("nom").replace(['\t', '\n'], " ");
            let e = vus.entry(id).or_insert((lat, lon, alt, nom));
            if alt > e.2 {
                e.2 = alt;
            }
        }
    }
    // Wikidata a des fautes : on ne garde que les sommets que le relief confirme a 1 km a la ronde.
    let r = recette::Recette::ouvrir(&d.recette);
    let lus: Vec<_> = vus.into_iter().collect();
    let gardes: Vec<String> = lus
        .par_iter()
        .filter_map(|(id, (lat, lon, alt, nom))| {
            let pas = 1.0 / 1200.0;
            let mut haut = f64::MIN;
            for j in -10..=10 {
                for i in -10..=10 {
                    let la = lat + j as f64 * pas;
                    haut = haut.max(r.relief(la, lon + i as f64 * pas / la.to_radians().cos().max(0.05)).ok()?);
                }
            }
            let ecart = alt - haut;
            (ecart > -60.0 - alt * 0.03 && ecart < 60.0 + alt * 0.05).then(|| format!("{id}\t{lat:.6}\t{lon:.6}\t{alt}\t{nom}\n"))
        })
        .collect();
    println!("   {} sommets gardes sur {}", gardes.len(), lus.len());
    poser(&d.recette.join("sommets.tsv"), format!("wikidata\tlatitude\tlongitude\taltitude\tnom\n{}", gardes.concat()).as_bytes())
}
