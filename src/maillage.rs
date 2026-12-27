//! Fabrique de formes low poly : tout est à facettes, coloré par sommet, sans texture.
use bevy::asset::RenderAssetUsages;
use bevy::mesh::PrimitiveTopology;
use bevy::prelude::*;
use coeur::terrain::*;

#[derive(Default)]
pub struct Forme { pos: Vec<[f32; 3]>, nor: Vec<[f32; 3]>, col: Vec<[f32; 4]>, graine: i64 }

pub fn teinte(h: u32) -> Vec3 {
    let c = Color::srgb_u8((h >> 16) as u8, (h >> 8) as u8, h as u8).to_linear();
    Vec3::new(c.red, c.green, c.blue)
}
impl Forme {
    pub fn tri(&mut self, a: Vec3, b: Vec3, c: Vec3, t: Vec3) {
        let n = (b - a).cross(c - a).normalize_or_zero();
        self.graine += 1;
        let v = 0.90 + 0.20 * hasard(self.graine, 5, 3) as f32;
        for p in [a, b, c] {
            self.pos.push(p.into());
            self.nor.push(n.into());
            self.col.push([t.x * v, t.y * v, t.z * v, 1.0]);
        }
    }
    pub fn quad(&mut self, a: Vec3, b: Vec3, c: Vec3, d: Vec3, t: Vec3) {
        self.tri(a, b, c, t);
        self.graine -= 1;
        self.tri(a, c, d, t);
    }
    /// Boîte ; `haut` rétrécit la face du dessus.
    pub fn boite(&mut self, m: Transform, d: Vec3, haut: f32, t: Vec3) {
        let p = |x: f32, y: f32, z: f32| { let k = if y > 0.0 { haut } else { 1.0 }; m.transform_point(Vec3::new(x * d.x * k, y * d.y, z * d.z * k)) };
        let v = [p(-1., -1., -1.), p(1., -1., -1.), p(1., -1., 1.), p(-1., -1., 1.), p(-1., 1., -1.), p(1., 1., -1.), p(1., 1., 1.), p(-1., 1., 1.)];
        for f in [[0, 1, 2, 3], [7, 6, 5, 4], [3, 2, 6, 7], [1, 0, 4, 5], [2, 1, 5, 6], [0, 3, 7, 4]] { self.quad(v[f[0]], v[f[1]], v[f[2]], v[f[3]], t); }
    }
    /// Cylindre ou cône tronqué, base en y=0.
    pub fn fut(&mut self, m: Transform, r0: f32, r1: f32, h: f32, n: usize, t: Vec3) {
        let p = |i: usize, r: f32, y: f32| { let a = i as f32 / n as f32 * std::f32::consts::TAU; m.transform_point(Vec3::new(a.cos() * r, y, a.sin() * r)) };
        let (bas, haut) = (m.transform_point(Vec3::ZERO), m.transform_point(Vec3::Y * h));
        for i in 0..n {
            let (a, b, c, d) = (p(i, r0, 0.0), p(i + 1, r0, 0.0), p(i + 1, r1, h), p(i, r1, h));
            if r1 > 0.001 { self.quad(a, d, c, b, t); self.tri(haut, c, d, t); } else { self.tri(a, haut, b, t); }
            self.tri(bas, a, b, t);
        }
    }
    /// Caillou : boule grossière et cabossée.
    pub fn caillou(&mut self, m: Transform, r: Vec3, cabosse: f32, graine: i64, t: Vec3) {
        let (n, k) = (6, 4);
        let p = |i: usize, j: usize| {
            let (a, b) = (i as f32 / n as f32 * std::f32::consts::TAU, j as f32 / k as f32 * std::f32::consts::PI);
            let q = if j == 0 || j == k { 0 } else { i % n };
            let u = 1.0 - cabosse * hasard(graine * 31 + q as i64, j as i64, 8) as f32;
            m.transform_point(Vec3::new(a.cos() * b.sin(), b.cos(), a.sin() * b.sin()) * r * u)
        };
        for i in 0..n { for j in 0..k {
            let (a, b, c, d) = (p(i, j), p(i + 1, j), p(i + 1, j + 1), p(i, j + 1));
            if j > 0 { self.tri(a, b, d, t); }
            if j < k - 1 { self.tri(b, c, d, t); }
        } }
    }
    pub fn fini(self) -> Mesh {
        Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD | RenderAssetUsages::MAIN_WORLD)
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.pos)
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.nor)
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.col)
    }
}
pub fn t(x: f32, y: f32, z: f32) -> Transform { Transform::from_xyz(x, y, z) }
pub fn ty(x: f32, y: f32, z: f32, a: f32) -> Transform { t(x, y, z).with_rotation(Quat::from_rotation_y(a)) }

/// Un morceau de paysage : sol, arbres, rochers, en une seule pièce.
pub fn morceau(ci: i32, cj: i32) -> Mesh {
    let mut f = Forme { graine: (ci as i64) * 7919 + cj as i64 * 104729, ..default() };
    let (x0, z0) = (ci as f64 * MORCEAU, cj as f64 * MORCEAU);
    let n = N as usize + 1;
    let mut h = vec![0.0f32; n * n];
    for j in 0..n { for i in 0..n { h[j * n + i] = hauteur(x0 + i as f64 * CELLULE, z0 + j as f64 * CELLULE) as f32; } }
    let (herbe, herbe2, terre, vase, roche, cendre) = (teinte(0x3f4636), teinte(0x4b4a38), teinte(0x5a4c3e), teinte(0x35291f), teinte(0x54555a), teinte(0x2c2a2a));
    for j in 0..n - 1 { for i in 0..n - 1 {
        let p = |a: usize, b: usize| Vec3::new((i + a) as f32 * CELLULE as f32, h[(j + b) * n + i + a], (j + b) as f32 * CELLULE as f32);
        let (a, b, c, d) = (p(0, 0), p(1, 0), p(0, 1), p(1, 1));
        for (u, v, w) in [(a, c, b), (b, c, d)] {
            let m = (u + v + w) / 3.0;
            let (x, z) = (x0 + m.x as f64, z0 + m.z as f64);
            let (dd, l) = ecart(x, z);
            let raide = 1.0 - (v - u).cross(w - u).normalize_or_zero().y;
            let mut c = herbe.lerp(herbe2, (relief(x / 23.0, z / 23.0, 70) * 0.5 + 0.5) as f32);
            let alt = (lisse(1230.0, 1420.0, dd) * (1.0 - lisse(1640.0, 1760.0, dd))) as f32;
            c = c.lerp(roche, alt * 0.45);
            c = c.lerp(roche, (raide * 3.4 - 0.35).clamp(0.0, 1.0));
            let ch = 1.0 - lisse(1.5, 2.7, l.abs()) as f32;
            let place = (1.0 - lisse(9.0, 15.0, (dd * dd + l * l).sqrt())) .max(1.0 - lisse(10.0, 18.0, ((dd - D_PORTE).powi(2) + l * l).sqrt())).max(1.0 - lisse(3.5, 6.5, ((dd - D_CAMP).powi(2) + (l + 4.5).powi(2)).sqrt())) as f32;
            c = c.lerp(cendre, (0.85 * (1.0 - lisse(20.0, 60.0, (dd - D_HAMEAU).hypot(l)))) as f32);
            c = c.lerp(terre, ch.max(place * 0.8));
            // la bande d'herbe entre les ornières
            if ch > 0.6 { c = c.lerp(herbe2, 0.25 * (1.0 - lisse(0.2, 0.5, l.abs())) as f32); }
            c = c.lerp(vase, (boue(x, z) * 0.9) as f32);
            if sous_eau(z, m.y as f64 - 0.15) > 0.0 { c = c.lerp(vase, 0.6); }
            f.tri(u, v, w, c);
        }
    } }
    for o in decors(ci, cj) {
        let y = sol(o.x, o.z).0 as f32;
        plante(&mut f, &o, Vec3::new((o.x - x0) as f32, y, (o.z - z0) as f32));
    }
    f.fini()
}
fn plante(f: &mut Forme, o: &Decor, p: Vec3) {
    let s = o.taille as f32;
    let m = Transform::from_translation(p).with_rotation(Quat::from_rotation_y(o.tour as f32)).with_scale(Vec3::splat(s));
    let g = (o.x * 13.0) as i64 ^ (o.z * 7.0) as i64;
    let r = |k: i64| hasard(g, k, 12) as f32;
    match o.genre {
        Genre::Sapin => {
            let bois = teinte(0x2e2620);
            let vert = teinte(0x1f2d29).lerp(teinte(0x2c3a30), r(1));
            f.fut(m * t(0.0, -0.4, 0.0), 0.26, 0.10, 3.4, 5, bois);
            let etages = 3 + (r(2) * 2.0) as i32;
            for k in 0..etages {
                let u = k as f32 / etages as f32;
                let penche = Quat::from_rotation_z((r(3 + k as i64) - 0.5) * 0.12);
                f.fut(m * t(0.0, 1.5 + u * 5.2, 0.0).with_rotation(penche * Quat::from_rotation_y(k as f32)), 1.85 * (1.0 - u * 0.72), 0.0, 3.0 - u * 0.7, 6, vert * (0.85 + 0.35 * u));
            }
        }
        Genre::ArbreMort => {
            let bois = teinte(0x2a2725);
            f.fut(m * t(0.0, -0.3, 0.0).with_rotation(Quat::from_rotation_z((r(1) - 0.5) * 0.25)), 0.22, 0.07, 4.6, 5, bois);
            for k in 0..4 {
                let q = Quat::from_rotation_y(k as f32 * 1.9 + r(k + 5) * 2.0) * Quat::from_rotation_z(0.7 + r(k + 9) * 0.5);
                f.fut(m * t(0.0, 1.9 + 0.65 * k as f32, 0.0).with_rotation(q), 0.07, 0.015, 1.7 - 0.25 * k as f32, 4, bois);
            }
        }
        Genre::Rocher => f.caillou(m * t(0.0, 0.1, 0.0), Vec3::new(1.05, 0.75, 0.9), 0.38, g, teinte(0x4d4f54)),
        Genre::Souche => f.fut(m * t(0.0, -0.2, 0.0), 0.34, 0.25, 0.75, 7, teinte(0x3b3128)),
        Genre::Herbe => {
            let c = teinte(0x59563f).lerp(teinte(0x3f4936), r(1));
            for k in 0..4 {
                let q = Quat::from_rotation_y(k as f32 * 1.6 + r(k));
                let b = m * t(0.0, -0.05, 0.0).with_rotation(q) * t(0.12, 0.0, 0.0);
                let haut = b.transform_point(Vec3::new(0.18, 0.42 + 0.3 * r(k + 3), 0.0));
                let (u, v) = (b.transform_point(Vec3::new(0.0, 0.0, -0.07)), b.transform_point(Vec3::new(0.0, 0.0, 0.07)));
                f.tri(u, haut, v, c); f.graine -= 1; f.tri(v, haut, u, c);
            }
        }
        Genre::Pierre => f.caillou(m, Vec3::new(0.24, 0.2, 0.2), 0.35, g, teinte(0x5c5c5e)),
        Genre::Piquet => { let c = teinte(0x3e342b); f.boite(m * t(0.0, 0.45, 0.0).with_rotation(Quat::from_rotation_z(0.12 * (r(1) - 0.5) * 4.0)), Vec3::new(0.055, 0.7, 0.055), 0.7, c); }
    }
}

/// Bâtiment : (forme éclairée, forme lumineuse éventuelle).
pub fn ouvrage(g: Ouvrage) -> (Mesh, Option<Mesh>) {
    let mut f = Forme { graine: g as i64 * 999, ..default() };
    let mut l = Forme::default();
    let (pierre, bois, chaume, enduit) = (teinte(0x56565a), teinte(0x37291f), teinte(0x3e372c), teinte(0x6b6152));
    let feu = Vec3::new(1.0, 0.42, 0.11);
    let mut a_lueur = false;
    match g {
        Ouvrage::Maison => {
            f.boite(t(0.0, 0.0, 0.0), Vec3::new(2.7, 1.0, 2.1), 1.0, pierre);
            f.boite(t(0.0, 1.8, 0.0), Vec3::new(2.6, 0.9, 2.0), 1.0, enduit);
            for x in [-2.6f32, -0.9, 0.9, 2.6] { for z in [-2.03f32, 2.03] { f.boite(t(x, 1.8, z), Vec3::new(0.09, 0.92, 0.06), 1.0, bois); } }
            for z in [-2.05f32, 2.05] { f.boite(t(0.0, 2.65, z), Vec3::new(2.7, 0.09, 0.07), 1.0, bois); }
            let (a, b) = (Vec3::new(-3.1, 2.5, -2.6), Vec3::new(3.1, 2.5, -2.6));
            let (c, d) = (Vec3::new(3.1, 2.5, 2.6), Vec3::new(-3.1, 2.5, 2.6));
            let (s, e) = (Vec3::new(-2.7, 4.7, 0.0), Vec3::new(2.7, 4.6, 0.0));
            f.quad(d, c, e, s, chaume); f.quad(b, a, s, e, chaume); f.tri(a, d, s, chaume); f.tri(c, b, e, chaume); f.quad(a, b, c, d, bois);
            f.boite(t(1.5, 4.5, -0.6), Vec3::new(0.35, 1.0, 0.35), 0.85, pierre);
            f.boite(t(-1.2, 0.95, 2.1), Vec3::new(0.45, 0.95, 0.05), 1.0, bois);
            l.boite(t(1.3, 1.75, 2.03), Vec3::new(0.32, 0.3, 0.03), 1.0, feu * 0.8); a_lueur = true;
        }
        Ouvrage::Ruine => {
            let noir = teinte(0x1f1c1b);
            let p2 = teinte(0x3f3d3e);
            f.boite(t(-2.4, 0.9, 0.0), Vec3::new(0.25, 1.4, 2.0), 0.8, p2);
            f.boite(t(0.2, 0.5, -2.0), Vec3::new(2.4, 0.9, 0.25), 0.9, p2);
            f.boite(t(2.3, 0.2, -0.8), Vec3::new(0.25, 0.7, 1.2), 0.8, p2);
            for (x, z, a, h) in [(-2.2f32, -1.8f32, 0.05f32, 2.4f32), (2.2, -1.8, -0.2, 1.7), (-2.1, 1.8, 0.25, 1.9), (1.8, 1.5, 0.9, 1.4)] {
                f.boite(t(x, h * 0.8, z).with_rotation(Quat::from_rotation_z(a) * Quat::from_rotation_x(a * 0.6)), Vec3::new(0.12, h, 0.12), 0.75, noir);
            }
            f.boite(t(0.2, 1.4, -0.3).with_rotation(Quat::from_euler(EulerRot::XYZ, 0.5, 0.4, 0.35)), Vec3::new(2.3, 0.11, 0.11), 1.0, noir);
            f.caillou(t(0.9, 0.0, 0.6), Vec3::new(0.9, 0.4, 0.8), 0.4, 3, noir);
        }
        Ouvrage::Croix => {
            f.caillou(t(0.0, 0.0, 0.0), Vec3::new(0.6, 0.35, 0.6), 0.3, 5, pierre);
            f.boite(t(0.0, 1.2, 0.0).with_rotation(Quat::from_rotation_z(0.06)), Vec3::new(0.09, 1.2, 0.09), 0.85, bois);
            f.boite(t(-0.03, 1.8, 0.0).with_rotation(Quat::from_rotation_z(0.03)), Vec3::new(0.55, 0.08, 0.07), 1.0, bois);
        }
        Ouvrage::Feu => {
            for k in 0..8 { let a = k as f32 * 0.785; f.caillou(t(a.cos() * 0.62, 0.05, a.sin() * 0.62), Vec3::new(0.18, 0.14, 0.16), 0.3, k as i64, pierre); }
            for k in 0..4 { let a = k as f32 * 1.6; f.boite(ty(a.cos() * 0.15, 0.14, a.sin() * 0.15, a) , Vec3::new(0.42, 0.06, 0.06), 1.0, teinte(0x1d1614)); }
        }
        Ouvrage::Porte => {
            for x in [-3.4f32, 3.4] {
                f.fut(t(x, -1.0, 0.0), 1.9, 1.7, 8.0, 8, pierre);
                f.fut(t(x, 7.0, 0.0), 2.15, 0.0, 2.6, 8, teinte(0x2b2a2e));
                l.boite(t(x * 0.62, 2.7, 1.45), Vec3::new(0.09, 0.16, 0.09), 0.5, feu * 2.5);
            }
            f.boite(t(0.0, 5.4, 0.0), Vec3::new(2.2, 1.1, 1.1), 1.0, pierre);
            for x in [-1.05f32, 1.05] { f.boite(t(x, 2.0, -0.6), Vec3::new(1.0, 2.4, 0.1), 1.0, bois); }
            a_lueur = true;
        }
        Ouvrage::Muraille => {
            f.boite(t(0.0, 2.0, 0.0), Vec3::new(6.2, 3.6, 0.9), 0.98, pierre);
            for k in 0..6 { f.boite(t(-5.2 + 2.1 * k as f32, 5.9, 0.35), Vec3::new(0.6, 0.5, 0.35), 1.0, pierre); }
        }
        Ouvrage::Tour => { tour(&mut f, pierre); l.boite(t(0.0, 29.0, 0.0), Vec3::splat(0.7), 0.4, feu * 3.0); a_lueur = true; }
        Ouvrage::Charrette => {
            let b = teinte(0x2f2823);
            f.boite(t(0.0, 0.35, 0.0).with_rotation(Quat::from_rotation_z(0.42)), Vec3::new(0.62, 0.05, 1.0), 1.0, b);
            f.boite(t(0.5, 0.75, 0.0).with_rotation(Quat::from_rotation_z(0.42)), Vec3::new(0.04, 0.2, 1.0), 1.0, b);
            f.boite(t(0.1, 0.25, -1.7).with_rotation(Quat::from_rotation_x(-0.12)), Vec3::new(0.04, 0.04, 0.8), 1.0, b);
            roue(&mut f, t(-1.5, 0.08, 0.8).with_rotation(Quat::from_rotation_z(1.45)), b);
        }
        Ouvrage::Puits => {
            f.fut(t(0.0, -0.3, 0.0), 0.95, 0.9, 1.1, 9, pierre);
            for x in [-0.8f32, 0.8] { f.boite(t(x, 1.3, 0.0), Vec3::new(0.07, 1.0, 0.07), 1.0, bois); }
            f.fut(t(0.0, 2.2, 0.0), 1.2, 0.0, 0.7, 4, chaume);
        }
        Ouvrage::Banc => f.caillou(t(0.0, 0.12, 0.0), Vec3::new(0.62, 0.30, 0.36), 0.18, 77, pierre),
    }
    (f.fini(), a_lueur.then(|| l.fini()))
}
fn tour(f: &mut Forme, c: Vec3) {
    f.fut(t(0.0, -3.0, 0.0), 4.4, 3.3, 29.0, 9, c);
    f.fut(t(0.0, 26.0, 0.0), 4.2, 4.2, 1.4, 9, c);
    for k in 0..4 { let a = k as f32 * 1.571 + 0.78; f.boite(ty(a.cos() * 3.2, 29.0, a.sin() * 3.2, -a), Vec3::new(0.4, 1.8, 0.4), 1.0, c); }
    f.fut(t(0.0, 30.8, 0.0), 4.7, 0.0, 6.5, 9, c * 0.6);
}
/// La tour vue de loin, posée sur sa colline, en ombre.
pub fn silhouette_tour() -> Mesh {
    let mut f = Forme::default();
    f.fut(t(0.0, -90.0, 0.0), 170.0, 9.0, 90.0, 9, Vec3::ONE);
    f.boite(t(0.0, 1.0, 0.0), Vec3::new(17.0, 5.0, 17.0), 0.96, Vec3::ONE);
    tour(&mut f, Vec3::ONE);
    f.fini()
}
pub fn cretes(rayon: f32, haut: f32, graine: i64) -> Mesh {
    let mut f = Forme::default();
    let n = 90;
    let h = |i: usize| { let i = (i % n) as i64; haut * (0.35 + 0.75 * hasard(i / 5, graine, 1) as f32 * hasard(i, graine, 2) as f32 + 0.25 * hasard(i, graine, 3) as f32) };
    for i in 0..n {
        let a = |k: usize| k as f32 / n as f32 * std::f32::consts::TAU;
        let p = |k: usize, y: f32| Vec3::new(a(k).cos() * rayon, y, a(k).sin() * rayon);
        f.quad(p(i, -220.0), p(i + 1, -220.0), p(i + 1, h(i + 1)), p(i, h(i)), Vec3::ONE);
    }
    f.fini()
}
pub fn dome() -> Mesh {
    let mut f = Forme::default();
    let (n, k) = (48, 24);
    let p = |i: usize, j: usize| { let (a, b) = (i as f32 / n as f32 * std::f32::consts::TAU, (j as f32 / k as f32) * 1.75); Vec3::new(a.cos() * b.sin(), b.cos(), a.sin() * b.sin()) };
    for i in 0..n { for j in 0..k { f.quad(p(i, j), p(i, j + 1), p(i + 1, j + 1), p(i + 1, j), Vec3::ONE); } }
    f.fini()
}
pub fn eau() -> Mesh {
    let mut f = Forme::default();
    let n = 26;
    for i in 0..n { for j in 0..n {
        let p = |a: usize, b: usize| Vec3::new((i + a) as f32 * 10.0 - 130.0, 0.035 * hasard((i + a) as i64, (j + b) as i64, 4) as f32 * 2.0, (j + b) as f32 * 4.4 - 57.0);
        f.quad(p(0, 0), p(0, 1), p(1, 1), p(1, 0), teinte(0x1c262b));
    } }
    f.fini()
}
fn roue(f: &mut Forme, m: Transform, c: Vec3) {
    let r = coeur::monde::RAYON_ROUE;
    let n = 12;
    for i in 0..n {
        let a = (i as f32 + 0.5) / n as f32 * std::f32::consts::TAU;
        f.boite(m * t(0.0, a.cos() * (r - 0.05), a.sin() * (r - 0.05)).with_rotation(Quat::from_rotation_x(a)), Vec3::new(0.04, 0.05, 0.155), 1.0, c);
    }
    for i in 0..4 { f.boite(m * Transform::from_rotation(Quat::from_rotation_x(i as f32 * 0.785)), Vec3::new(0.02, r - 0.08, 0.028), 1.0, c); }
    f.boite(m, Vec3::new(0.09, 0.09, 0.09), 1.0, c * 0.7);
}
pub fn mesh_roue() -> Mesh { let mut f = Forme::default(); roue(&mut f, Transform::IDENTITY, teinte(0x5a4634)); f.fini() }
pub fn charrette() -> Mesh {
    let mut f = Forme::default();
    let (b, b2) = (teinte(0x66503b), teinte(0x4b3a2b));
    for i in 0..5 { f.boite(t(-0.49 + 0.245 * i as f32, 0.0, 0.0), Vec3::new(0.115, 0.03, 0.95), 1.0, b); }
    for x in [-0.62f32, 0.62] {
        for y in [0.13f32, 0.33] { f.boite(t(x, y, 0.0), Vec3::new(0.025, 0.07, 0.95), 1.0, b); }
        for z in [-0.88f32, 0.0, 0.88] { f.boite(t(x * 1.05, 0.17, z), Vec3::new(0.03, 0.27, 0.035), 1.0, b2); }
    }
    for y in [0.13f32, 0.33] { f.boite(t(0.0, y, -0.93), Vec3::new(0.6, 0.07, 0.025), 1.0, b); }
    f.boite(t(0.0, 0.16, 0.93), Vec3::new(0.6, 0.1, 0.025), 1.0, b);
    f.boite(t(0.0, -0.1, 0.1), Vec3::new(0.80, 0.05, 0.05), 1.0, b2);
    for x in [-0.42f32, 0.42] {
        f.boite(t(x, -0.02, -0.7), Vec3::new(0.04, 0.045, 1.65), 1.0, b2);
        f.boite(t(x, 0.02, -2.2).with_rotation(Quat::from_rotation_x(-0.12)), Vec3::new(0.03, 0.03, 0.22), 1.0, b2);
    }
    f.boite(t(0.62, 0.75, -0.9), Vec3::new(0.025, 0.42, 0.025), 1.0, b2);
    f.boite(t(0.72, 1.14, -0.9), Vec3::new(0.12, 0.02, 0.02), 1.0, b2);
    f.fini()
}
pub fn pied_charrette() -> Mesh {
    let mut f = Forme::default();
    for x in [-0.45f32, 0.45] { f.boite(t(x, -0.30, 0.0), Vec3::new(0.035, 0.31, 0.035), 1.0, teinte(0x4b3a2b)); }
    f.fini()
}
pub fn lanterne() -> Mesh { let mut f = Forme::default(); f.boite(t(0.0, 0.0, 0.0), Vec3::new(0.055, 0.08, 0.055), 0.8, Vec3::new(3.0, 1.35, 0.4)); f.fini() }
pub fn cube() -> Mesh { let mut f = Forme::default(); f.boite(Transform::IDENTITY, Vec3::splat(0.5), 1.0, Vec3::ONE); f.fini() }
pub fn flamme() -> Mesh { let mut f = Forme::default(); f.fut(Transform::IDENTITY, 0.2, 0.0, 1.0, 4, Vec3::new(5.0, 1.7, 0.32)); f.fini() }
pub fn flocon() -> Mesh { let mut f = Forme::default(); f.caillou(Transform::IDENTITY, Vec3::splat(0.022), 0.2, 1, Vec3::splat(0.55)); f.fini() }

pub fn objet(i: usize) -> Mesh {
    use coeur::monde::Forme as F;
    let m = coeur::monde::MARCHANDISE[i];
    let d = Vec3::from(m.demi);
    let mut f = Forme { graine: i as i64 * 50, ..default() };
    let fer = teinte(0x3a3b40);
    match m.forme {
        F::Sac => {
            let c = teinte(0x8a7a5a);
            f.boite(t(0.0, -d.y * 0.45, 0.0), Vec3::new(d.x * 0.92, d.y * 0.55, d.z * 0.92), 1.08, c);
            f.boite(t(0.0, d.y * 0.55, 0.0), Vec3::new(d.x * 0.98, d.y * 0.45, d.z * 0.98), 0.72, c);
            f.boite(t(d.x * 0.95, d.y * 0.2, 0.0), Vec3::new(0.06, 0.05, 0.09), 1.0, c * 0.7);
        }
        F::Tonneau => {
            let c = teinte(0x6d4c33);
            f.fut(t(0.0, -d.y, 0.0), d.x * 0.82, d.x, d.y, 9, c);
            f.fut(t(0.0, 0.0, 0.0), d.x, d.x * 0.82, d.y, 9, c);
            for y in [-0.68f32, -0.28, 0.2, 0.6] { f.fut(t(0.0, y * d.y, 0.0), d.x * (1.03 - 0.17 * y.abs()), d.x * (1.03 - 0.17 * (y + 0.12).abs()), d.y * 0.12, 9, fer); }
        }
        F::Caisse | F::Lourde => {
            let c = if m.forme == F::Lourde { teinte(0x4a3b33) } else { teinte(0x7a6245) };
            f.boite(Transform::IDENTITY, d * 0.96, 1.0, c);
            for x in [-1.0f32, 1.0] { for z in [-1.0f32, 1.0] { f.boite(t(x * (d.x - 0.03), 0.0, z * (d.z - 0.03)), Vec3::new(0.035, d.y, 0.035), 1.0, c * 0.6); } }
            for y in [-0.85f32, 0.85] { for z in [-1.0f32, 1.0] { f.boite(t(0.0, y * d.y, z * (d.z - 0.015)), Vec3::new(d.x, 0.035, 0.02), 1.0, c * 0.6); } }
            if m.forme == F::Lourde { for x in [-0.5f32, 0.5] { f.boite(t(x * d.x, 0.0, 0.0), Vec3::new(0.03, d.y * 1.01, d.z * 1.01), 1.0, fer); } }
        }
        F::Jarre => {
            let c = teinte(0x8f5237);
            f.fut(t(0.0, -d.y, 0.0), d.x * 0.55, d.x, d.y * 0.9, 8, c);
            f.fut(t(0.0, -0.1 * d.y, 0.0), d.x, d.x * 0.5, d.y * 0.7, 8, c);
            f.fut(t(0.0, 0.6 * d.y, 0.0), d.x * 0.45, d.x * 0.6, d.y * 0.32, 8, c * 0.8);
            f.fut(t(0.0, 0.9 * d.y, 0.0), d.x * 0.42, d.x * 0.36, d.y * 0.1, 6, teinte(0x9c9076));
        }
        F::Rouleau => {
            let c = teinte(0x5b2f35);
            f.fut(t(0.0, -d.y, 0.0), d.x, d.x, 2.0 * d.y, 8, c);
            for y in [-0.6f32, 0.55] { f.fut(t(0.0, y * d.y, 0.0), d.x * 1.06, d.x * 1.06, 0.04, 8, teinte(0x9c9076)); }
        }
    }
    f.fini()
}
/// Morceaux d'un marcheur : [corps, tête, bras, jambe]. Origine des membres à l'articulation.
pub fn personnage(cape: u32, peau: u32, vieux: bool) -> [Mesh; 4] {
    let (c, p) = (teinte(cape), teinte(peau));
    let braies = teinte(0x2e2a27);
    let mut b = Forme { graine: cape as i64, ..default() };
    b.boite(t(0.0, 0.32, 0.0), Vec3::new(0.21, 0.30, 0.14), 1.05, c);
    b.fut(t(0.0, -0.22, 0.0), 0.33, 0.20, 0.45, 8, c * 0.9);
    b.fut(t(0.0, 0.52, 0.0), 0.29, 0.10, 0.17, 8, c * 1.15);
    b.boite(t(0.0, 0.10, 0.0), Vec3::new(0.215, 0.035, 0.155), 1.0, teinte(0x3a2a1c));
    if !vieux { b.boite(t(0.0, 0.36, 0.22), Vec3::new(0.16, 0.18, 0.09), 0.85, teinte(0x4d3d2c)); b.fut(t(-0.2, 0.56, 0.24).with_rotation(Quat::from_rotation_z(-1.571)), 0.075, 0.075, 0.4, 6, teinte(0x6b6350)); }
    let mut h = Forme { graine: 3, ..default() };
    h.boite(t(0.0, 0.12, -0.015), Vec3::new(0.085, 0.115, 0.095), 0.95, p);
    h.boite(t(0.0, 0.11, -0.125), Vec3::new(0.018, 0.03, 0.02), 1.0, p);
    if vieux {
        h.boite(t(0.0, 0.025, -0.09), Vec3::new(0.075, 0.075, 0.045), 1.1, teinte(0x8d8a84));
        h.fut(t(0.0, 0.19, 0.0), 0.125, 0.09, 0.09, 7, teinte(0x4b4238));
    } else {
        h.boite(t(0.0, 0.14, 0.045), Vec3::new(0.12, 0.15, 0.085), 0.9, c * 0.85);
        h.boite(t(0.0, 0.255, -0.03), Vec3::new(0.12, 0.05, 0.13), 0.6, c * 0.85);
    }
    let mut a = Forme { graine: 9, ..default() };
    a.boite(t(0.0, -0.17, 0.0), Vec3::new(0.055, 0.18, 0.06), 1.15, c);
    a.boite(t(0.0, -0.44, 0.0), Vec3::new(0.042, 0.11, 0.045), 1.1, c * 0.75);
    a.boite(t(0.0, -0.585, 0.0), Vec3::new(0.035, 0.045, 0.045), 1.0, p);
    let mut j = Forme { graine: 11, ..default() };
    j.boite(t(0.0, -0.22, 0.0), Vec3::new(0.07, 0.23, 0.08), 1.1, braies);
    j.boite(t(0.0, -0.60, 0.0), Vec3::new(0.06, 0.19, 0.065), 1.1, braies * 0.9);
    j.boite(t(0.0, -0.80, -0.045), Vec3::new(0.065, 0.05, 0.125), 0.9, teinte(0x35261b));
    [b.fini(), h.fini(), a.fini(), j.fini()]
}
