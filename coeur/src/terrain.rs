//! Le sentier et ses alentours. Tout est calculé : aucune carte n'est stockée.
//! `d` = distance parcourue le long du voyage (en mètres), `l` = écart au centre du sentier.
//! Le voyage avance vers -Z, donc d = -z.

pub const CELLULE: f64 = 1.5;
pub const N: i32 = 32;
pub const MORCEAU: f64 = CELLULE * N as f64;

pub const D_RENCONTRE: f64 = 640.0;
pub const D_GUE: f64 = 900.0;
pub const D_HAMEAU: f64 = 1175.0;
pub const D_CAMP: f64 = 1525.0;
pub const D_PORTE: f64 = 1960.0;
pub const D_FIN_CARTE: f64 = 2060.0;
pub const NIVEAU_EAU: f64 = 1.95;

pub fn lisse(a: f64, b: f64, x: f64) -> f64 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
fn bosse(x: f64, centre: f64, largeur: f64) -> f64 {
    let u = (x - centre) / largeur;
    (-u * u).exp()
}
/// Nombre pseudo-aléatoire stable entre 0 et 1.
pub fn hasard(i: i64, j: i64, k: u64) -> f64 {
    let mut h = (i as u64).wrapping_mul(0x9E3779B97F4A7C15)
        ^ (j as u64).wrapping_mul(0xC2B2AE3D27D4EB4F)
        ^ k.wrapping_mul(0x165667B19E3779F9);
    h ^= h >> 30;
    h = h.wrapping_mul(0xBF58476D1CE4E5B9);
    h ^= h >> 27;
    h = h.wrapping_mul(0x94D049BB133111EB);
    h ^= h >> 31;
    (h >> 11) as f64 / (1u64 << 53) as f64
}
fn bruit(x: f64, z: f64, k: u64) -> f64 {
    let (i, j) = (x.floor(), z.floor());
    let (u, v) = (x - i, z - j);
    let (u, v) = (u * u * (3.0 - 2.0 * u), v * v * (3.0 - 2.0 * v));
    let (i, j) = (i as i64, j as i64);
    let a = hasard(i, j, k) * (1.0 - u) + hasard(i + 1, j, k) * u;
    let b = hasard(i, j + 1, k) * (1.0 - u) + hasard(i + 1, j + 1, k) * u;
    (a * (1.0 - v) + b * v) * 2.0 - 1.0
}
pub fn relief(x: f64, z: f64, k: u64) -> f64 {
    bruit(x, z, k) * 0.6 + bruit(x * 2.1, z * 2.1, k + 1) * 0.28 + bruit(x * 4.3, z * 4.3, k + 2) * 0.12
}

/// Centre du sentier.
pub fn centre(d: f64) -> f64 {
    let f = lisse(-10.0, 120.0, d) * (1.0 - lisse(D_PORTE - 130.0, D_PORTE, d) * 0.0);
    f * (36.0 * (d / 141.0).sin() + 17.0 * (d / 57.0 + 1.1).sin())
}
pub fn pente_centre(d: f64) -> f64 {
    (centre(d + 0.5) - centre(d - 0.5)) / 1.0
}
pub fn ecart(x: f64, z: f64) -> (f64, f64) {
    let d = -z;
    let p = pente_centre(d);
    (d, (x - centre(d)) / (1.0 + p * p).sqrt())
}

const PROFIL: &[(f64, f64)] = &[
    (-200.0, 12.0), (0.0, 12.0), (110.0, 13.0), (220.0, 9.0), (320.0, 5.0), (400.0, 4.2), (480.0, 4.4),
    (580.0, 10.0), (660.0, 13.0), (740.0, 11.0), (810.0, 6.0), (870.0, 2.3), (900.0, 1.55), (930.0, 2.4),
    (1010.0, 7.0), (1110.0, 14.0), (1200.0, 17.0), (1290.0, 25.0), (1390.0, 34.0), (1470.0, 39.0),
    (1530.0, 40.0), (1600.0, 38.0), (1700.0, 30.0), (1800.0, 23.0), (1900.0, 21.0), (1960.0, 21.5), (2300.0, 22.0),
];
/// Altitude du sentier.
pub fn profil(d: f64) -> f64 {
    let p = PROFIL;
    let d = d.clamp(p[0].0, p[p.len() - 1].0 - 0.01);
    let i = p.windows(2).position(|w| d < w[1].0).unwrap_or(p.len() - 2);
    let pente = |i: usize| -> f64 {
        if i == 0 || i == p.len() - 1 { 0.0 } else { (p[i + 1].1 - p[i - 1].1) / (p[i + 1].0 - p[i - 1].0) }
    };
    let (a, b) = (p[i], p[i + 1]);
    let h = b.0 - a.0;
    let t = (d - a.0) / h;
    let (t2, t3) = (t * t, t * t * t);
    (2.0 * t3 - 3.0 * t2 + 1.0) * a.1 + (t3 - 2.0 * t2 + t) * h * pente(i)
        + (-2.0 * t3 + 3.0 * t2) * b.1 + (t3 - t2) * h * pente(i + 1)
}
fn largeur(d: f64) -> f64 {
    2.1 + 13.0 * bosse(d, 0.0, 26.0) + 4.0 * bosse(d, D_RENCONTRE, 12.0) + 9.0 * bosse(d, D_HAMEAU, 24.0)
        + 7.0 * bosse(d, D_CAMP, 14.0) + 16.0 * bosse(d, D_PORTE + 15.0, 30.0)
}
/// 0 = pas de ravin, 1 = le vide à droite du sentier.
pub fn ravin(d: f64) -> f64 {
    lisse(1270.0, 1310.0, d) * (1.0 - lisse(1440.0, 1475.0, d))
}
/// Passages caillouteux où la charrette secoue.
pub fn cahots(d: f64) -> f64 {
    let z = |a: f64, b: f64| lisse(a, a + 15.0, d) * (1.0 - lisse(b, b + 15.0, d));
    0.35 + 0.65 * (z(540.0, 600.0) + z(745.0, 800.0) + z(1075.0, 1120.0) + z(1240.0, 1430.0) + 0.9 * z(1600.0, 1790.0)).min(1.0)
}
pub fn hauteur(x: f64, z: f64) -> f64 {
    let (d, l) = ecart(x, z);
    let a = l.abs();
    let w = largeur(d);
    let hors = lisse(w, w + 11.0, a);
    let eau = bosse(d, D_GUE, 26.0);
    let mut h = profil(d) + 0.34 * cahots(d) * bruit(x * 0.52, z * 0.52, 9);
    // au col, la route penche vers le vide
    h -= 0.075 * ravin(d) * l.clamp(-4.0, 4.0);
    // ornières : deux creux là où passent les roues
    h -= 0.05 * (bosse(a, 0.8, 0.5)) * (1.0 - hors);
    h += hors * 2.6 * relief(x / 19.0, z / 19.0, 20) * (1.0 - 0.6 * eau);
    let murs = lisse(w + 6.0, 105.0, a) * (34.0 + 26.0 * relief(x / 74.0, z / 74.0, 40)) * (1.0 - 0.93 * eau);
    let v = if l > 0.0 { ravin(d) } else { 0.0 };
    let vide = lisse(4.2, 34.0, a) * -38.0;
    h + murs * (1.0 - v) + vide * v
}
/// Altitude et normale sur les facettes réellement affichées (sol = image).
pub fn sol(x: f64, z: f64) -> (f64, [f64; 3]) {
    let (gx, gz) = (x / CELLULE, z / CELLULE);
    let (i, j) = (gx.floor(), gz.floor());
    let (u, v) = (gx - i, gz - j);
    let h = |a: f64, b: f64| hauteur((i + a) * CELLULE, (j + b) * CELLULE);
    let (h10, h01) = (h(1.0, 0.0), h(0.0, 1.0));
    let (y, sx, sz) = if u + v < 1.0 {
        let h00 = h(0.0, 0.0);
        (h00 + u * (h10 - h00) + v * (h01 - h00), h10 - h00, h01 - h00)
    } else {
        let h11 = h(1.0, 1.0);
        (h11 + (1.0 - u) * (h01 - h11) + (1.0 - v) * (h10 - h11), h11 - h01, h11 - h10)
    };
    let n = [-sx / CELLULE, 1.0, -sz / CELLULE];
    let q = (n[0] * n[0] + 1.0 + n[2] * n[2]).sqrt();
    (y, [n[0] / q, 1.0 / q, n[2] / q])
}
pub fn boue(x: f64, z: f64) -> f64 {
    let (d, l) = ecart(x, z);
    let zone = lisse(355.0, 385.0, d) * (1.0 - lisse(455.0, 480.0, d))
        + 0.6 * lisse(1010.0, 1025.0, d) * (1.0 - lisse(1050.0, 1065.0, d));
    zone * (1.0 - lisse(4.0, 9.0, l.abs())) * (0.72 + 0.28 * bruit(x * 0.3, z * 0.3, 77))
}
pub fn sous_eau(z: f64, y: f64) -> f64 {
    if (-z - D_GUE).abs() < 60.0 { (NIVEAU_EAU - y).max(0.0) } else { 0.0 }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Genre { Sapin, ArbreMort, Rocher, Herbe, Pierre, Piquet, Souche }
#[derive(Clone, Copy, Debug)]
pub struct Decor { pub genre: Genre, pub x: f64, pub z: f64, pub taille: f64, pub tour: f64 }
impl Decor {
    pub fn rayon(&self) -> f64 {
        match self.genre {
            Genre::Sapin => 0.28 * self.taille,
            Genre::ArbreMort => 0.22 * self.taille,
            Genre::Rocher => 0.85 * self.taille,
            Genre::Souche => 0.35 * self.taille,
            _ => 0.0,
        }
    }
}
/// Vrai si l'endroit doit rester dégagé (villages, camp, rencontre).
fn reserve(d: f64, l: f64) -> bool {
    let z = |c: f64, r: f64| (d - c).powi(2) + l * l < r * r;
    z(0.0, 34.0) || z(D_RENCONTRE, 9.0) || z(D_HAMEAU, 27.0) || z(D_CAMP, 15.0) || z(D_PORTE + 12.0, 46.0)
}
pub fn decors(ci: i32, cj: i32) -> Vec<Decor> {
    let mut v = Vec::new();
    let pas = 3.0;
    let n = (MORCEAU / pas) as i64;
    for a in 0..n {
        for b in 0..n {
            let (i, j) = (ci as i64 * n + a, cj as i64 * n + b);
            let r = |k| hasard(i, j, k);
            let x = (i as f64 + 0.15 + 0.7 * r(1)) * pas;
            let z = (j as f64 + 0.15 + 0.7 * r(2)) * pas;
            let (d, l) = ecart(x, z);
            let al = l.abs();
            if al < 2.9 || al > 125.0 || reserve(d, l) { continue; }
            if sous_eau(z, hauteur(x, z)) > 0.0 { continue; }
            let foret = relief(x / 60.0, z / 60.0, 60);
            // la forêt s'éclaircit en montant, et brûle autour du hameau
            let brule = bosse(d, D_HAMEAU, 95.0);
            let alt = lisse(1230.0, 1420.0, d) * (1.0 - lisse(1640.0, 1760.0, d));
            let densite = (0.34 + 0.75 * foret).clamp(0.03, 0.8) * (1.0 - 0.8 * alt) * lisse(3.5, 11.0, al);
            let t = r(3);
            let g = r(4);
            let (genre, taille) = if t < densite {
                if g < 0.10 + 0.9 * brule { (Genre::ArbreMort, 0.8 + 0.7 * r(5)) } else { (Genre::Sapin, 0.75 + 0.95 * r(5)) }
            } else if t > 0.965 - 0.05 * alt { (Genre::Rocher, 0.35 + 1.2 * r(5) * r(5) * lisse(3.0, 8.0, al)) }
            else if t > 0.945 { (Genre::Souche, 0.8 + 0.5 * r(5)) }
            else if t > 0.55 { (Genre::Herbe, 0.6 + 0.8 * r(5)) }
            else { continue };
            v.push(Decor { genre, x, z, taille, tour: r(6) * 6.283 });
        }
    }
    // bornes et piquets le long du sentier
    let zmax = (cj as f64 + 1.0) * MORCEAU;
    let k0 = (-zmax / 13.0).ceil() as i64;
    for k in k0.. {
        let d = k as f64 * 13.0;
        if d > -zmax + MORCEAU { break; }
        let cote = if hasard(k, 0, 90) < 0.5 { -1.0 } else { 1.0 };
        let l = cote * (2.7 + 0.5 * hasard(k, 1, 90));
        let x = centre(d) + l * (1.0 + pente_centre(d).powi(2)).sqrt();
        if (x / MORCEAU).floor() as i32 != ci || d < 30.0 || d > D_PORTE - 20.0 || reserve(d, l) { continue; }
        if sous_eau(-d, hauteur(x, -d)) > 0.0 { continue; }
        let r = hasard(k, 2, 90);
        if r < 0.4 { v.push(Decor { genre: Genre::Pierre, x, z: -d, taille: 0.7 + 0.6 * hasard(k, 3, 90), tour: r * 15.0 }); }
        else if r < 0.62 { v.push(Decor { genre: Genre::Piquet, x, z: -d, taille: 1.0, tour: r * 9.0 }); }
    }
    v
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Ouvrage { Maison, Ruine, Croix, Feu, Porte, Muraille, Tour, Charrette, Puits, Banc }
/// Bâtiments placés à la main : (genre, d, écart, orientation, taille).
pub const OUVRAGES: &[(Ouvrage, f64, f64, f64, f64)] = &[
    (Ouvrage::Maison, -6.0, -13.0, 0.4, 1.0), (Ouvrage::Maison, 8.0, 14.5, -0.5, 1.15),
    (Ouvrage::Maison, -21.0, 8.0, 0.1, 1.25), (Ouvrage::Maison, 22.0, -14.0, 1.2, 0.85), (Ouvrage::Puits, 2.0, 9.0, 0.0, 1.0),
    (Ouvrage::Croix, 251.0, 4.2, 0.2, 1.0), (Ouvrage::Charrette, 432.0, -4.8, 0.7, 1.0),
    (Ouvrage::Ruine, 1162.0, -11.0, 0.3, 1.1), (Ouvrage::Ruine, 1186.0, 12.5, -0.6, 1.0), (Ouvrage::Ruine, 1196.0, -13.0, 1.1, 1.3),
    (Ouvrage::Ruine, 1158.0, 13.0, 0.9, 0.9), (Ouvrage::Croix, 1181.0, -6.0, 0.0, 1.5),
    (Ouvrage::Feu, D_CAMP, -5.0, 0.0, 1.0), (Ouvrage::Banc, D_CAMP + 1.9, -5.4, 0.25, 1.0), (Ouvrage::Banc, D_CAMP - 1.9, -4.9, 0.0, 1.0),
    (Ouvrage::Porte, D_PORTE + 14.0, 0.0, 0.0, 1.0),
    (Ouvrage::Muraille, D_PORTE + 14.0, -12.0, 0.0, 1.0), (Ouvrage::Muraille, D_PORTE + 14.0, 12.0, 0.0, 1.0),
    (Ouvrage::Muraille, D_PORTE + 14.0, -24.0, 0.0, 1.0), (Ouvrage::Muraille, D_PORTE + 14.0, 24.0, 0.0, 1.0),
    (Ouvrage::Tour, D_PORTE + 34.0, 9.0, 0.0, 1.0), (Ouvrage::Maison, D_PORTE - 10.0, -15.0, 0.6, 1.0), (Ouvrage::Maison, D_PORTE - 14.0, 15.0, -0.7, 1.1),
];
pub fn lieu(d: f64, l: f64) -> (f64, f64) {
    (centre(d) + l * (1.0 + pente_centre(d).powi(2)).sqrt(), -d)
}
