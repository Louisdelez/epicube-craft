//! Le feu de plein air (`docs/plan-realisme.md`) : a quelle vitesse il court dans l'herbe, et s'il court. La loi est celle que le CSIRO a tiree
//! de cent vingt et un feux allumes dans les savanes du nord de l'Australie (Cheney, Gould et Catchpole, 1998) ; celle de l'herbe a demi
//! verte, de Cruz et d'autres (2015). L'eau de l'herbe morte suit l'air (McArthur, 1966), comme la pente (le meme).

/// L'eau que garde l'herbe morte, en centiemes de son poids sec, selon l'air qui l'entoure.
pub fn eau(degres: f32, humide: f32) -> f32 {
    (9.58 - 0.205 * degres + 0.138 * humide).max(1.5)
}

/// Ce que cette eau laisse au feu : 1 sans elle, 0 quand il ne peut plus courir. `vent` en metres par seconde.
pub fn sec(eau: f32, vent: f32) -> f32 {
    let v = if eau < 12.0 {
        (-0.108 * eau).exp()
    } else if vent * 3.6 < 10.0 {
        0.684 - 0.0342 * eau
    } else {
        0.547 - 0.0228 * eau
    };
    v.max(0.0)
}

/// Ce que l'herbe encore verte lui laisse. `morte` : la part de paille, de 0 a 1 ; sous un cinquieme, il ne court pas.
pub fn paille(morte: f32) -> f32 {
    if morte <= 0.2 { 0.0 } else { (1.036 / (1.0 + 103.989 * (-9.96 * (morte - 0.2)).exp())).min(1.0) }
}

/// Sa vitesse (m/s) sous ce vent, sur le plat, dans une herbe haute toute seche dont les brins gardent `eau`.
pub fn course(vent: f32, eau: f32) -> f32 {
    let u = vent * 3.6;
    let v = if u < 5.0 { 0.054 + 0.269 * u } else { 1.4 + 0.838 * (u - 5.0).powf(0.844) };
    v / 3.6 * sec(eau, vent)
}

/// Le vent allonge sa tache en ellipse (Alexander, 1985) : l'excentricite de celle-ci.
pub fn allonge(vent: f32) -> f32 {
    let long = (1.1 * (vent * 3.6).powf(0.464)).max(1.0);
    (1.0 - 1.0 / (long * long)).sqrt()
}

/// La part de sa vitesse qu'il garde dans une direction. `cos` : celui de l'angle avec le vent.
pub fn cap(cos: f32, allonge: f32) -> f32 {
    (1.0 - allonge) / (1.0 - allonge * cos)
}

/// Ce que la pente y change. `monte` : sa tangente, dans la direction ou il va. Il va deux fois plus vite tous les dix degres, jusqu'a trente ;
/// en descendant, jamais moins de la moitie (Sullivan et d'autres, 2014).
pub fn pente(monte: f32) -> f32 {
    let k = (monte.abs().atan().to_degrees().min(30.0) / 10.0).exp2();
    if monte >= 0.0 { k } else { k / (2.0 * k - 1.0) }
}

/// La longueur de ses flammes (m), d'apres ce qu'il brule par seconde (Byram, 1959) : trois cent cinquante grammes d'herbe au metre carre.
pub fn flamme(course: f32) -> f32 {
    0.0775 * (18_000.0 * 0.35 * course).powf(0.46)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Les feux du CSIRO : un vent de 2,9 a 7,1 m/s, 2,7 a 12,1 % d'eau ; ils ont couru de 0,29 a 2,07 m/s.
    #[test]
    fn il_court_comme_ceux_du_csiro() {
        for (vent, eau) in [(2.9, 12.1), (4.0, 8.0), (5.0, 6.0), (7.1, 5.0)] {
            println!("vent {vent} m/s, {eau} % d'eau : {:.2} m/s, flammes de {:.1} m", course(vent, eau), flamme(course(vent, eau)));
        }
        assert!((0.25..0.45).contains(&course(2.9, 12.1)) && (1.5..2.2).contains(&course(7.1, 5.0)));
        // Sans vent, il rampe : un metre toutes les deux ou trois minutes.
        assert!((60.0..240.0).contains(&(1.0 / course(0.0, 6.0))), "{}", 1.0 / course(0.0, 6.0));
        // Les deux bouts de la loi se touchent : a cinq kilometres a l'heure, et a douze pour cent d'eau.
        assert!((course(4.99 / 3.6, 6.0) / course(5.0 / 3.6, 6.0) - 1.0).abs() < 0.01 && (sec(11.99, 1.0) - sec(12.01, 1.0)).abs() < 0.01 && (sec(11.99, 9.0) - sec(12.01, 9.0)).abs() < 0.01);
    }

    /// Il ne court ni dans l'herbe verte, ni dans l'air plein d'eau.
    #[test]
    fn l_herbe_verte_et_l_air_mouille_l_arretent() {
        assert!(paille(0.1) == 0.0 && paille(0.5) < 0.2 && paille(0.75) > 0.6 && paille(1.0) > 0.99);
        assert!(eau(32.0, 20.0) < 6.5 && (10.0..15.0).contains(&eau(20.0, 50.0)));
        assert!(course(6.0, eau(8.0, 98.0)) < 0.15 * course(6.0, eau(30.0, 25.0)) && course(1.0, eau(2.0, 100.0)) == 0.0);
    }

    /// Le vent l'etire ; la pente le presse en montant, et le retient en descendant.
    #[test]
    fn le_vent_et_la_pente_le_menent() {
        let e = allonge(20.0 / 3.6);
        // Le grand axe (devant et derriere) sur le petit : quatre et demi pour un, sous un vent de vingt kilometres a l'heure.
        let large = (0..180).map(|a| (a as f32).to_radians()).map(|a| cap(a.cos(), e) * a.sin()).fold(0.0, f32::max);
        let rapport = (1.0 + cap(-1.0, e)) / (2.0 * large);
        println!("ellipse : {rapport:.1} pour 1");
        assert!((4.0..4.9).contains(&rapport) && cap(1.0, e) == 1.0 && allonge(0.0) == 0.0 && cap(-1.0, 0.0) == 1.0);
        let dix = 10f32.to_radians().tan();
        assert!((pente(dix) - 2.0).abs() < 0.01 && (pente(-dix) - 2.0 / 3.0).abs() < 0.01 && pente(0.0) == 1.0 && pente(3.0) == 8.0);
    }
}
