use coeur::{monde::*, terrain::*};
const H: &str = include_str!("../../assets/histoire/voyage1.txt");

fn voyage(aide: bool, cordes: bool, campe: bool) -> Monde {
    let mut m = Monde::nouveau(H).unwrap();
    for _ in 0..60 { m.pas(&Entrees::default()); }
    m.range(&[0, 1, 2, 3, 4, 5], cordes);
    for _ in 0..60 { m.pas(&Entrees::default()); }
    let mut e = Entrees::default();
    let mut dernier = 0.0; let mut t0 = m.temps; let mut boue_max: f32 = 0.0;
    let mut chutes = vec![];
    while !m.fini && m.temps < 4200.0 {
        e = Entrees { lacet: e.lacet, ..Default::default() };
        if m.est_renversee() { println!("VERSE à {:.0} m", m.distance()); break; }
        let d = m.distance();
        if !m.recit.choix.is_empty() && m.recit.temps_choix() < 0.7 {
            e.choix = Some(if m.recit.scene() == Some("rencontre") { if aide { 0 } else { 2 } } else { 0 });
        }
        let attend = (m.recit.a("aide") && !m.recit.a("en_route")) || (d > 636.0 && d < 660.0 && !m.recit.a("aide") && !m.recit.a("refus"));
        if m.recit.a("aide") && !m.dedans(CAISSE) && !m.recit.a("en_route") {
            for i in [5] { if m.objets[i].corde.is_some() { } }
            m.range(&[CAISSE], cordes);
        }
        if campe && !m.camp_fait && m.distance_charrette() > D_CAMP - 2.0 {
            if m.tire { e.action = true; }
            else { let p = m.au_sol(D_CAMP, -5.0) - m.joueur.pos; e.lacet = (-p.x).atan2(-p.z); e.avant = 1.0; if m.cible() == Cible::Feu { e.action = true; } }
        } else if m.assis || m.arrive { }
        else if !m.tire {
            let p = m.char_pose.transform_point(coeur::Vector::new(1.6, 0.0, -2.1)) - m.joueur.pos;
            if m.cible() == Cible::Brancards { e.action = true; }
            else {
                let q = m.char_pose.transform_point(coeur::Vector::new(0.0, 0.0, -2.1)) - m.joueur.pos;
                let w = if p.length() < 1.2 || q.length() < 1.7 { q } else { p };
                e.lacet = (-w.x).atan2(-w.z); e.avant = 1.0;
            }
        } else if attend { if m.auto { e.auto = true; } }
        else if !m.auto { e.auto = true; }
        e.effort = m.tire && m.joueur.vitesse < 0.45 && m.souffle > 0.3;
        m.pas(&e);
        boue_max = boue_max.max(m.effort);
        if m.recit.ligne.is_none() && false { }
        for (i, o) in m.objets.iter().enumerate().take(6) { if !o.charge && !chutes.contains(&i) { chutes.push(i); println!("   -> {} tombe à {:.0} m", o.m.nom, m.distance()); } }
        if m.bruits.contains(&Bruit::Corde) { println!("   -> corde lâche à {:.0} m", m.distance()); }
        m.bruits.clear();
        assert!(m.char_pose.translation.is_finite());
        if d - dernier > 98.0 {
            println!("{:5.0} m  {:4.1} min  {:.2} m/s  effort max {:.2} souffle {:.2} chargés {} cordes {} usure {:?} maur {:.1} m",
                d, m.temps / 60.0, (d - dernier) / (m.temps - t0) as f64, boue_max, m.souffle,
                m.objets.iter().filter(|o| o.charge).count(), m.cordes(),
                m.objets.iter().map(|o| (o.usure * 100.0) as i32).collect::<Vec<_>>(), (m.maur.pos - m.joueur.pos).length());
            dernier = d; t0 = m.temps; boue_max = 0.0;
        }
    }
    println!("FIN {:.1} min, parole {:.1} min, paie {:?}, états {:?}\nscènes {:?}", m.temps / 60.0, m.recit.parole / 60.0, m.paie_finale,
        m.objets.iter().map(|o| (o.etat * 100.0) as i32).collect::<Vec<_>>(), m.recit.jouees);
    m
}
#[test]
fn avec_maur() { let m = voyage(true, true, true); assert!(m.fini); assert!(m.recit.jouees.iter().any(|j| j == "fin_a")); }
#[test]
fn seul() { let m = voyage(false, true, false); assert!(m.fini); assert!(m.recit.jouees.iter().any(|j| j == "fin_e")); }
#[test]
fn sans_corde() { voyage(true, false, true); }

/// Un joueur qui charge vraiment à la main : va chercher, prend, porte, pose, arrime.
#[test]
fn chargement_a_la_main() {
    let mut m = Monde::nouveau(H).unwrap();
    for _ in 0..90 { m.pas(&Entrees::default()); }
    let vise = |m: &Monde, q: coeur::Vector| { let w = q - m.joueur.pos; ((-w.x).atan2(-w.z), (w.x * w.x + w.z * w.z).sqrt()) };
    let places = [(0, 0.6), (3, -0.55), (2, 0.0), (1, 0.6), (4, 0.1)];
    for (i, z) in places {
        let (mut phase, mut attente) = (0, 0);
        for k in 0..3600 {
            let mut e = Entrees { tangage: -0.05, ..Default::default() };
            let cote = m.char_pose.transform_point(coeur::Vector::new(-1.25, 0.0, z));
            let centre = m.char_pose.transform_point(coeur::Vector::new(0.0, 0.0, z));
            match phase {
                0 => { let (a, l) = vise(&m, m.objets[i].maintenant.translation); e.lacet = a; if l > 1.0 { e.avant = 1.0; } else if m.cible() == Cible::Objet(i) { e.action = true; phase = 1; } else { attente += 1; assert!(attente < 200, "objet {i} hors d'atteinte : {:?}", m.cible()); } }
                1 => { let (a, l) = vise(&m, cote); e.lacet = a; e.avant = 1.0; if l < 0.25 { phase = 2; attente = 0; } }
                2 => { let (a, _) = vise(&m, centre); e.lacet = a; attente += 1; if attente > 70 { println!("renversée {} lacet joueur {:.2} ; lâché {i} à {:?}, tenu {:?}, joueur {:?}", m.est_renversee(), m.joueur.lacet, m.char_pose.inverse_transform_point(m.objets[i].maintenant.translation), m.tenu, m.char_pose.inverse_transform_point(m.joueur.pos)); e.action = true; phase = 3; attente = 0; } }
                _ => { let (a, _) = vise(&m, centre); e.lacet = a; attente += 1; if attente == 60 { println!("objet {i} : {:?} cible {:?}", m.dedans(i), m.cible()); e.corde = true; } if attente > 70 { println!("  posé en {:.1} s", k as f32 / 60.0); break; } }
            }
            m.pas(&e);
        }
        assert!(m.dedans(i), "l'objet {i} n'est pas dans la charrette");
    }
    println!("cordes {} états {:?}", m.cordes(), m.objets.iter().map(|o| o.etat).collect::<Vec<_>>());
    assert!(m.cordes() >= 2);
}
#[test]
fn sauvegarde() {
    let mut m = Monde::nouveau(H).unwrap();
    m.range(&[0, 1, 2, 3, 4, 5], true);
    for _ in 0..120 { m.pas(&Entrees::default()); }
    let s: String = m.sauver().lines().map(|l| if l.starts_with("d ") { "d 1390\n".into() } else { format!("{l}\n") }).collect();
    let mut n = Monde::nouveau(H).unwrap();
    n.charger(&s).unwrap();
    for _ in 0..300 { n.pas(&Entrees::default()); }
    println!("{:?} / {:?}", m.objets.iter().map(|o| o.charge).collect::<Vec<_>>(), n.objets.iter().map(|o| o.charge).collect::<Vec<_>>());
    assert!(n.objets.iter().filter(|o| o.charge).count() >= 5);
    assert_eq!(n.cordes(), m.cordes());
    assert!(!n.est_renversee());
    println!("reprise à {:.0} m", n.distance());
}
