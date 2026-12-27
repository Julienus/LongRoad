//! Le monde simulé : marcheur, charrette, marchandise, compagnon, moments du voyage.
use crate::recit::Recit;
use crate::terrain::{self as t, *};
use rapier3d::prelude::*;
use std::collections::HashMap;

pub const DT: f32 = 1.0 / 60.0;
const SOUS_PAS: usize = 2;
pub const CORDES_MAX: usize = 4;
pub const BRANCARD: [f32; 3] = [0.0, 0.05, -2.1];
pub const ROUE: [f32; 3] = [0.82, -0.1, 0.1];
pub const RAYON_ROUE: f32 = 0.55;
pub const CAISSE: usize = 6;

const G_SOL: Group = Group::GROUP_1;
const G_CHARRETTE: Group = Group::GROUP_2;
const G_OBJET: Group = Group::GROUP_3;
fn groupes(m: Group, f: Group) -> InteractionGroups { InteractionGroups::new(m, f, InteractionTestMode::And) }

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Forme { Sac, Tonneau, Caisse, Jarre, Rouleau, Lourde }
#[derive(Clone, Copy)]
pub struct Modele { pub nom: &'static str, pub forme: Forme, pub masse: f32, pub demi: [f32; 3], pub fragile: f32, pub craint_eau: f32, pub prix: i32 }
pub const MARCHANDISE: [Modele; 7] = [
    Modele { nom: "Sac de grain", forme: Forme::Sac, masse: 26.0, demi: [0.36, 0.17, 0.24], fragile: 0.25, craint_eau: 0.06, prix: 8 },
    Modele { nom: "Sac de grain", forme: Forme::Sac, masse: 26.0, demi: [0.36, 0.17, 0.24], fragile: 0.25, craint_eau: 0.06, prix: 8 },
    Modele { nom: "Tonneau de sel", forme: Forme::Tonneau, masse: 38.0, demi: [0.25, 0.36, 0.25], fragile: 0.6, craint_eau: 0.10, prix: 20 },
    Modele { nom: "Caisse de clous", forme: Forme::Caisse, masse: 30.0, demi: [0.27, 0.19, 0.24], fragile: 0.35, craint_eau: 0.02, prix: 14 },
    Modele { nom: "Jarre d'huile", forme: Forme::Jarre, masse: 14.0, demi: [0.19, 0.28, 0.19], fragile: 2.2, craint_eau: 0.0, prix: 24 },
    Modele { nom: "Rouleau de drap", forme: Forme::Rouleau, masse: 9.0, demi: [0.13, 0.46, 0.13], fragile: 0.1, craint_eau: 0.12, prix: 16 },
    Modele { nom: "Caisse de Maur", forme: Forme::Lourde, masse: 44.0, demi: [0.30, 0.27, 0.27], fragile: 0.0, craint_eau: 0.0, prix: 0 },
];

pub struct Objet {
    pub corps: RigidBodyHandle,
    pub m: Modele,
    pub etat: f32,
    pub corde: Option<ImpulseJointHandle>,
    pub usure: f32,
    pub visible: bool,
    pub charge: bool,
    v0: Vector,
    v1: Vector,
    dedans: f32,
    avant: Pose,
    pub maintenant: Pose,
}
impl Objet {
    pub fn pose(&self, a: f32) -> Pose { self.avant.lerp(&self.maintenant, a) }
}

#[derive(Default, Clone, Debug)]
pub struct Entrees {
    pub avant: f32, pub droite: f32, pub lacet: f32, pub tangage: f32,
    pub effort: bool, pub action: bool, pub corde: bool, pub auto: bool,
    pub tourner: f32, pub choix: Option<usize>,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Bruit { Choc(f32), Corde, Cloche(f32), Noue, Bascule, Pose }

#[derive(Clone, Copy)]
pub struct Marcheur { pub pos: Vector, pub avant: Vector, pub lacet: f32, pub vitesse: f32, pub phase: f32 }
impl Marcheur {
    pub fn vue(&self, a: f32) -> Vector { self.avant.lerp(self.pos, a) }
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Cible { Objet(usize), Brancards, Redresser, Feu, Rien }

pub struct Monde {
    pub phys: PhysicsWorld,
    pub origine: (f64, f64),
    pub joueur: Marcheur,
    pub souffle: f32,
    pub auto: bool,
    pub charrette: RigidBodyHandle,
    pieds: Vec<ColliderHandle>,
    char_avant: Pose,
    pub char_pose: Pose,
    pub tire: bool,
    pub tour_roue: f32,
    pub objets: Vec<Objet>,
    pub tenu: Option<usize>,
    tour_tenu: f32,
    pub maur: Marcheur,
    pub maur_pousse: bool,
    pub recit: Recit,
    pub bruits: Vec<Bruit>,
    pub temps: f32,
    pub repos: f32,
    pub assis: bool,
    pub camp_fait: bool,
    pub arrive: bool,
    pub fini: bool,
    pub effort: f32,
    pub message: Option<(String, f32)>,
    pub a_sauver: bool,
    renverse: bool,
    terrains: HashMap<(i32, i32), Vec<ColliderHandle>>,
    obstacles: HashMap<(i32, i32), Vec<Decor>>,
    vy: f32,
    tangage: f32,
    pub paie_finale: Option<(i32, i32, usize)>,
    depose: f32,
    provisoire: (Vec<ImpulseJointHandle>, f32),
    incident: f32,
}

fn v(a: [f32; 3]) -> Vector { Vector::new(a[0], a[1], a[2]) }
pub fn tourne_y(a: f32) -> Rotation { Rotation::from_rotation_y(a) }
pub fn vers(lacet: f32) -> Vector { Vector::new(-lacet.sin(), 0.0, -lacet.cos()) }
fn ecart_angle(a: f32, b: f32) -> f32 { let mut d = (b - a) % std::f32::consts::TAU; if d > std::f32::consts::PI { d -= std::f32::consts::TAU } if d < -std::f32::consts::PI { d += std::f32::consts::TAU } d }

impl Monde {
    pub fn nouveau(histoire: &str) -> Result<Self, String> {
        let mut phys = PhysicsWorld::new();
        phys.gravity = Vector::new(0.0, -9.81, 0.0);
        phys.integration_parameters.dt = DT / SOUS_PAS as f32;
        let nul = Marcheur { pos: Vector::ZERO, avant: Vector::ZERO, lacet: 0.0, vitesse: 0.0, phase: 0.0 };
        let mut m = Monde {
            phys, origine: (0.0, 0.0), joueur: nul, souffle: 1.0, auto: false, charrette: RigidBodyHandle::invalid(), pieds: vec![],
            char_avant: Pose::identity(), char_pose: Pose::identity(), tire: false, tour_roue: 0.0, objets: vec![], tenu: None, tour_tenu: 0.0,
            maur: nul, maur_pousse: false, recit: Recit::nouveau(histoire)?, bruits: vec![], temps: 0.0, repos: 0.0, assis: false, camp_fait: false,
            arrive: false, fini: false, effort: 0.0, message: None, a_sauver: false, renverse: false,
            terrains: HashMap::new(), obstacles: HashMap::new(), vy: 0.0, incident: 0.0, tangage: -0.3, paie_finale: None, depose: 0.0, provisoire: (vec![], 0.0),
        };
        m.construit_charrette();
        for i in 0..MARCHANDISE.len() { m.construit_objet(i); }
        // la marchandise attend au départ, à côté de la charrette
        for (i, (d, l)) in [(6.4, -2.6), (5.5, -2.7), (4.2, -2.5), (3.0, -2.6), (2.0, -2.9), (1.0, -2.6), (D_RENCONTRE + 1.0, -3.1)].into_iter().enumerate() {
            m.place_objet(i, d, l, 0.3 * i as f32);
        }
        m.place_charrette(4.0);
        m.regle_pieds();
        let p = m.au_sol(-2.2, 1.3);
        m.joueur = Marcheur { pos: p, avant: p, lacet: 0.3, vitesse: 0.0, phase: 0.0 };
        let p = m.au_sol(D_RENCONTRE, -4.3);
        m.maur = Marcheur { pos: p, avant: p, lacet: -1.6, vitesse: 0.0, phase: 0.0 };
        m.charge_terrain();
        Ok(m)
    }
    fn construit_charrette(&mut self) {
        let h = self.phys.insert_body(RigidBodyBuilder::dynamic().can_sleep(false).angular_damping(0.4).build());
        let g = groupes(G_CHARRETTE, G_SOL | G_OBJET);
        let mut mur = |p: [f32; 3], d: [f32; 3], masse: f32| {
            self.phys.insert_collider(ColliderBuilder::cuboid(d[0], d[1], d[2]).translation(v(p)).mass(masse).friction(0.75).collision_groups(g).build(), Some(h))
        };
        mur([0.0, 0.0, 0.0], [0.62, 0.04, 0.95], 34.0);
        mur([0.62, 0.2, 0.0], [0.035, 0.2, 0.95], 4.0);
        mur([-0.62, 0.2, 0.0], [0.035, 0.2, 0.95], 4.0);
        mur([0.0, 0.2, -0.93], [0.6, 0.2, 0.035], 3.0);
        mur([0.0, 0.14, 0.93], [0.6, 0.14, 0.035], 3.0);
        mur([0.42, 0.0, -1.6], [0.035, 0.035, 0.7], 2.5);
        mur([-0.42, 0.0, -1.6], [0.035, 0.035, 0.7], 2.5);
        for x in [0.45, -0.45] {
            let c = self.phys.insert_collider(ColliderBuilder::cuboid(0.04, 0.30, 0.04).translation(Vector::new(x, -0.34, -0.85)).mass(0.8).friction(1.0).collision_groups(groupes(G_CHARRETTE, G_SOL)).build(), Some(h));
            self.pieds.push(c);
        }
        for x in [ROUE[0], -ROUE[0]] {
            self.phys.insert_collider(ColliderBuilder::ball(0.38).translation(Vector::new(x, ROUE[1], ROUE[2])).mass(9.0).friction(0.3).collision_groups(groupes(G_CHARRETTE, G_SOL)).build(), Some(h));
        }
        self.charrette = h;
    }
    fn construit_objet(&mut self, i: usize) {
        let m = MARCHANDISE[i];
        let d = m.demi;
        let c = match m.forme {
            Forme::Tonneau | Forme::Jarre | Forme::Rouleau => ColliderBuilder::cylinder(d[1], d[0]),
            Forme::Sac => ColliderBuilder::round_cuboid(d[0] - 0.08, d[1] - 0.08, d[2] - 0.08, 0.08),
            _ => ColliderBuilder::cuboid(d[0], d[1], d[2]),
        };
        let frot = if m.forme == Forme::Sac { 0.9 } else { 0.5 };
        let corps = self.phys.insert_body(RigidBodyBuilder::dynamic().angular_damping(0.6).linear_damping(0.05).ccd_enabled(true).build());
        self.phys.insert_collider(c.mass(m.masse).friction(frot).restitution(0.02).collision_groups(groupes(G_OBJET, G_SOL | G_CHARRETTE | G_OBJET)).build(), Some(corps));
        self.objets.push(Objet { corps, m, etat: 1.0, corde: None, usure: 0.0, visible: true, charge: false, v0: Vector::ZERO, v1: Vector::ZERO, dedans: 0.0, avant: Pose::identity(), maintenant: Pose::identity() });
    }

    // ---- repères ----
    pub fn local(&self, x: f64, y: f64, z: f64) -> Vector { Vector::new((x - self.origine.0) as f32, y as f32, (z - self.origine.1) as f32) }
    pub fn global(&self, p: Vector) -> (f64, f64) { (p.x as f64 + self.origine.0, p.z as f64 + self.origine.1) }
    pub fn sol(&self, p: Vector) -> (f32, Vector) {
        let (x, z) = self.global(p);
        let (h, n) = t::sol(x, z);
        (h as f32, Vector::new(n[0] as f32, n[1] as f32, n[2] as f32))
    }
    pub fn au_sol(&self, d: f64, l: f64) -> Vector { let (x, z) = lieu(d, l); self.local(x, t::sol(x, z).0, z) }
    pub fn distance(&self) -> f64 { -self.global(self.joueur.pos).1 }
    pub fn distance_charrette(&self) -> f64 { -self.global(self.char_pose.translation).1 }
    fn lacet_sentier(d: f64) -> f32 { (-pente_centre(d)).atan() as f32 }

    fn place_objet(&mut self, i: usize, d: f64, l: f64, tour: f32) {
        let p = self.au_sol(d, l) + Vector::new(0.0, self.objets[i].m.demi[1] + 0.05, 0.0);
        self.met_objet(i, Pose::from_parts(p, tourne_y(tour)));
    }
    fn met_objet(&mut self, i: usize, p: Pose) {
        let o = &mut self.objets[i];
        let b = &mut self.phys.bodies[o.corps];
        b.set_position(p, true); b.set_linvel(Vector::ZERO, true); b.set_angvel(Vector::ZERO, true);
        o.avant = p; o.maintenant = p; o.v0 = Vector::ZERO;
    }
    pub fn place_charrette(&mut self, d: f64) {
        let p = self.au_sol(d, 0.0) + Vector::new(0.0, 0.68, 0.0);
        let (_, n) = self.sol(p);
        let r = Rotation::from_rotation_arc(Vector::Y, n) * tourne_y(Self::lacet_sentier(d));
        let p = Pose::from_parts(p, r);
        let b = &mut self.phys.bodies[self.charrette];
        b.set_position(p, true); b.set_linvel(Vector::ZERO, true); b.set_angvel(Vector::ZERO, true);
        self.char_avant = p; self.char_pose = p;
    }
    /// Déplace l'origine du calcul : la physique reste précise même à 20 km du départ.
    fn recentre(&mut self) {
        let p = self.joueur.pos;
        if p.x.abs().max(p.z.abs()) < 240.0 { return; }
        let q = |a: f32| (a as f64 / MORCEAU).round() * MORCEAU;
        let (dx, dz) = (q(p.x), q(p.z));
        self.origine.0 += dx; self.origine.1 += dz;
        let s = Vector::new(dx as f32, 0.0, dz as f32);
        let corps: Vec<_> = self.objets.iter().map(|o| o.corps).chain([self.charrette]).collect();
        for h in corps { let b = &mut self.phys.bodies[h]; let p = b.translation() - s; b.set_translation(p, true); }
        for cs in self.terrains.values() { for c in cs { let c = &mut self.phys.colliders[*c]; let p = c.translation() - s; c.set_translation(p); } }
        for o in &mut self.objets { o.avant.translation -= s; o.maintenant.translation -= s; }
        self.char_avant.translation -= s; self.char_pose.translation -= s;
        for m in [&mut self.joueur, &mut self.maur] { m.pos -= s; m.avant -= s; }
    }
    fn morceau(&self, p: Vector) -> (i32, i32) { let (x, z) = self.global(p); ((x / MORCEAU).floor() as i32, (z / MORCEAU).floor() as i32) }
    fn charge_terrain(&mut self) {
        let mut veut = std::collections::HashSet::new();
        for p in [self.joueur.pos, self.phys.bodies[self.charrette].translation()] {
            let (x, z) = self.global(p);
            let r = |a: f64, s: f64| ((a + s * 22.0) / MORCEAU).floor() as i32;
            for i in r(x, -1.0)..=r(x, 1.0) { for j in r(z, -1.0)..=r(z, 1.0) { veut.insert((i, j)); } }
        }
        let vieux: Vec<_> = self.terrains.keys().filter(|k| !veut.contains(k)).copied().collect();
        for k in vieux { for c in self.terrains.remove(&k).unwrap() { self.phys.remove_collider(c); } self.obstacles.remove(&k); }
        for k in veut {
            if self.terrains.contains_key(&k) { continue; }
            let (x0, z0) = (k.0 as f64 * MORCEAU, k.1 as f64 * MORCEAU);
            let n = N as usize + 1;
            let mut pts = Vec::with_capacity(n * n);
            for j in 0..n { for i in 0..n {
                let (x, z) = (i as f64 * CELLULE, j as f64 * CELLULE);
                pts.push(Vector::new(x as f32, hauteur(x0 + x, z0 + z) as f32, z as f32));
            } }
            let mut tri = Vec::new();
            for j in 0..n - 1 { for i in 0..n - 1 {
                let a = (j * n + i) as u32; let (b, c, d) = (a + 1, a + n as u32, a + n as u32 + 1);
                tri.push([a, c, b]); tri.push([b, c, d]);
            } }
            let mut cs = vec![];
            let forme = SharedShape::trimesh_with_flags(pts, tri, TriMeshFlags::FIX_INTERNAL_EDGES).expect("terrain");
            let base = self.local(x0, 0.0, z0);
            cs.push(self.phys.insert_collider(ColliderBuilder::new(forme).translation(base).friction(0.9).collision_groups(groupes(G_SOL, G_CHARRETTE | G_OBJET)).build(), None));
            let mut obs = decors(k.0, k.1);
            obs.retain(|o| o.rayon() > 0.0);
            for o in &obs {
                if ecart(o.x, o.z).1.abs() > 25.0 { continue; }
                let p = self.local(o.x, hauteur(o.x, o.z), o.z);
                let c = if o.genre == Genre::Rocher { ColliderBuilder::ball(o.rayon() as f32) } else { ColliderBuilder::cylinder(1.2, o.rayon() as f32) };
                cs.push(self.phys.insert_collider(c.translation(p).friction(0.6).collision_groups(groupes(G_SOL, G_CHARRETTE | G_OBJET)).build(), None));
            }
            self.terrains.insert(k, cs);
            self.obstacles.insert(k, obs);
        }
        // un objet loin de tout s'endort au lieu de tomber dans le vide
        for i in 0..self.objets.len() {
            let h = self.objets[i].corps;
            let p = self.phys.bodies[h].translation();
            let (x, z) = self.global(p);
            let r = |a: f64, s: f64| ((a + s * 1.5) / MORCEAU).floor() as i32;
            let ok = [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)].iter().all(|(a, b)| self.terrains.contains_key(&(r(x, *a), r(z, *b))));
            let b = &mut self.phys.bodies[h];
            if b.is_enabled() != ok { b.set_enabled(ok); }
        }
    }

    // ---- charrette ----
    fn dans_charrette(&self, p: Vector) -> Option<Vector> {
        let q = self.phys.bodies[self.charrette].position().inverse_transform_point(p);
        (q.x.abs() < 0.72 && q.z.abs() < 1.05 && q.y > -0.1 && q.y < 1.9).then_some(q)
    }
    pub fn dedans(&self, i: usize) -> bool { self.objets[i].charge }
    pub fn charge_totale(&self) -> f32 { self.objets.iter().filter(|o| o.charge).map(|o| o.m.masse).sum() }
    pub fn cordes(&self) -> usize { self.objets.iter().filter(|o| o.corde.is_some()).count() }
    pub fn corps_charrette(&self) -> &RigidBody { &self.phys.bodies[self.charrette] }
    pub fn vue_charrette(&self, a: f32) -> Pose { self.char_avant.lerp(&self.char_pose, a) }
    pub fn est_renversee(&self) -> bool { self.renverse }

    fn forces_charrette(&mut self, h: f32) {
        let b = &self.phys.bodies[self.charrette];
        let p = *b.position();
        let (haut, droite) = (p.rotation * Vector::Y, p.rotation * Vector::X);
        let mut roule = 0.0;
        let mut forces = vec![];
        for cote in [1.0f32, -1.0] {
            let c = p.transform_point(Vector::new(ROUE[0] * cote, ROUE[1], ROUE[2]));
            let (hs, n) = self.sol(c);
            if haut.dot(n) < 0.35 { continue; }
            let dist = (c.y - hs) * n.y;
            let vc = b.velocity_at_point(c);
            let av = n.cross(droite).normalize_or_zero();
            if cote > 0.0 { roule = vc.dot(-av); }
            let comp = RAYON_ROUE - dist;
            if comp <= 0.0 { continue; }
            let k = 30000.0 * comp.min(0.25) - 2300.0 * vc.dot(n);
            if k <= 0.0 { continue; }
            let (x, z) = self.global(c);
            let boue = boue(x, z) as f32;
            let eau = sous_eau(z, hs as f64) as f32;
            let pied = c - n * dist;
            let vl = vc.dot(droite);
            let mu = 0.85 - 0.4 * boue;
            let lat = (-vl * k / 9.81 / h * 0.25).clamp(-mu * k, mu * k);
            // quand on lâche, les roues sont calées
            let crr = if self.tire { 0.030 + 0.24 * boue + 0.10 * eau.min(0.5) } else { 0.7 };
            let va = vc.dot(av);
            let res = -(va / 0.08).clamp(-1.0, 1.0) * crr * k;
            forces.push((n * k + droite * lat + av * res, pied));
        }
        let (z, y) = (self.global(p.translation).1, p.translation.y);
        let noye = sous_eau(z, y as f64 - 0.3) as f32;
        let b = &mut self.phys.bodies[self.charrette];
        for (f, q) in forces { b.apply_impulse_at_point(f * h, q, true); }
        if noye > 0.0 { let vit = b.linvel(); b.apply_impulse(-vit * noye * 90.0 * h, true); }
        self.tour_roue += roule * h / RAYON_ROUE;
    }
    fn tire_charrette(&mut self, h: f32, vj: Vector, effort: bool) {
        let b = &mut self.phys.bodies[self.charrette];
        let p = b.position().transform_point(v(BRANCARD));
        let vb = b.velocity_at_point(p);
        let main = self.joueur.pos + Vector::new(0.0, 0.86, 0.0);
        let e = main - p;
        let max = if effort && self.souffle > 0.02 { 1150.0 } else { 640.0 };
        let mut f = Vector::new(e.x, 0.0, e.z) * 5200.0 + (vj - Vector::new(vb.x, 0.0, vb.z)) * 700.0;
        let n = f.length();
        if n > max { f *= max / n; }
        self.effort += ((n.min(max) / 640.0) - self.effort) * 0.05;
        f.y = (e.y * 9000.0 - vb.y * 900.0).clamp(-650.0, 900.0);
        b.apply_impulse_at_point(f * h, p, true);
        // garder la charrette dans l'axe des bras, et un peu d'équilibre
        let haut = b.rotation() * Vector::Y;
        let av = b.rotation() * -Vector::Z;
        let roulis = b.angvel().dot(av);
        let penche = av.dot(Vector::Y.cross(haut));
        b.apply_torque_impulse(av * (-roulis * 60.0 - penche.clamp(-0.3, 0.3) * 260.0) * h, true);
        if self.maur_pousse {
            let hz = Vector::new(av.x, 0.0, av.z).normalize_or_zero();
            b.apply_impulse(hz * 230.0 * h, true);
        }
    }
    /// On repose les brancards en douceur au lieu de les laisser tomber.
    fn depose_charrette(&mut self, h: f32) {
        self.depose -= h;
        let b = &mut self.phys.bodies[self.charrette];
        let p = b.position().transform_point(v(BRANCARD));
        let vb = b.velocity_at_point(p);
        let f = ((-0.35 - vb.y) * 1500.0).clamp(-200.0, 800.0);
        b.apply_impulse_at_point(Vector::new(0.0, f * h, 0.0), p, true);
    }
    fn regle_pieds(&mut self) {
        for c in &self.pieds { let c = &mut self.phys.colliders[*c]; let ok = !self.tire; if c.is_enabled() != ok { c.set_enabled(ok); } }
        // au repos, la charrette est calée : elle verse moins facilement pendant qu'on charge
        self.phys.bodies[self.charrette].set_angular_damping(if self.tire { 0.4 } else { 6.0 });
    }

    // ---- gestes ----
    pub fn cible(&self) -> Cible {
        if self.tenu.is_some() || self.tire || self.assis { return Cible::Rien; }
        let j = self.joueur;
        let av = vers(j.lacet);
        let plat = |p: Vector| Vector::new(p.x - j.pos.x, 0.0, p.z - j.pos.z);
        let note = |p: Vector, portee: f32| -> Option<f32> {
            let e = plat(p);
            let l = e.length();
            if l > portee || (p.y - j.pos.y).abs() > 2.2 { return None; }
            let c = if l < 0.5 { (e.dot(av) / l.max(0.01)).max(0.7) } else { e.dot(av) / l };
            (c > 0.35).then_some(l * 0.7 + (1.0 - c) * 7.0)
        };
        let mut mieux = (Cible::Rien, 99.0);
        if self.renverse {
            if plat(self.char_pose.translation).length() < 2.8 { return Cible::Redresser; }
        } else {
            let p = self.char_pose.transform_point(v(BRANCARD));
            let l = plat(p).length();
            if l < 1.2 { mieux = (Cible::Brancards, 0.4 + l); }
        }
        for (i, o) in self.objets.iter().enumerate() {
            if !o.visible || (i == CAISSE && !self.recit.a("aide")) { continue; }
            if let Some(mut n) = note(o.maintenant.translation, 2.3) {
                n -= 0.25 * (o.maintenant.translation.y - j.pos.y); // celui du dessus d'abord
                if n < mieux.1 { mieux = (Cible::Objet(i), n); }
            }
        }
        if mieux.0 == Cible::Rien && !self.camp_fait {
            if plat(self.au_sol(D_CAMP, -5.0)).length() < 4.0 { return Cible::Feu; }
        }
        mieux.0
    }
    pub fn charrette_au_camp(&self) -> bool { (self.distance_charrette() - D_CAMP).abs() < 22.0 }
    fn action(&mut self) {
        if self.assis { if self.recit.libre() { self.assis = false; } return; }
        if self.tenu.take().is_some() { self.bruits.push(Bruit::Pose); return; }
        if self.tire { self.tire = false; self.auto = false; self.regle_pieds(); return; }
        match self.cible() {
            Cible::Objet(i) => { self.denoue(i); self.tenu = Some(i); self.tour_tenu = 0.0; }
            Cible::Brancards => {
                self.tire = true;
                self.regle_pieds();
                let mut p = self.char_pose.transform_point(v(BRANCARD));
                p.y = self.sol(p).0;
                self.joueur.pos = p;
            }
            Cible::Redresser => {
                let av = self.char_pose.rotation * -Vector::Z;
                let lacet = (-av.x).atan2(-av.z);
                let mut p = self.char_pose.translation;
                p.y = self.sol(p).0 + 0.8;
                let b = &mut self.phys.bodies[self.charrette];
                b.set_position(Pose::from_parts(p, tourne_y(lacet)), true);
                b.set_linvel(Vector::ZERO, true); b.set_angvel(Vector::ZERO, true);
                self.renverse = false;
                self.dit("La charrette est debout. Il faut tout recharger.");
            }
            Cible::Feu => {
                if !self.charrette_au_camp() { self.dit("Pas sans la charrette."); return; }
                self.assis = true; self.camp_fait = true; self.souffle = 1.0;
                for o in &mut self.objets { o.usure = 0.0; }
                self.recit.pose("camp", 1);
                self.a_sauver = true;
            }
            Cible::Rien => {}
        }
    }
    pub fn dit(&mut self, s: &str) { self.message = Some((s.into(), 4.0)); }
    fn denoue(&mut self, i: usize) { if let Some(j) = self.objets[i].corde.take() { self.phys.remove_impulse_joint(j); } }
    fn attache(&mut self, i: usize) {
        let c = *self.phys.bodies[self.charrette].position();
        let o = *self.phys.bodies[self.objets[i].corps].position();
        let j = FixedJointBuilder::new().local_frame1(c.inv_mul(&o)).local_frame2(Pose::identity()).build();
        self.objets[i].corde = Some(self.phys.insert_impulse_joint(self.charrette, self.objets[i].corps, j));
    }
    fn noue(&mut self) {
        let Cible::Objet(i) = (if self.tire { Cible::Rien } else { self.cible() }) else { return };
        if self.objets[i].corde.is_some() { self.denoue(i); self.bruits.push(Bruit::Noue); return; }
        if !self.dedans(i) { self.dit("Il faut d'abord le poser dans la charrette."); return; }
        if self.cordes() >= CORDES_MAX { self.dit("Plus de corde. Il faut en défaire une."); return; }
        self.attache(i);
        self.objets[i].usure = 0.0;
        self.bruits.push(Bruit::Noue);
    }
    fn porte(&mut self) {
        let Some(i) = self.tenu else { return };
        let j = self.joueur;
        let haut = (0.95 + (self.tangage + 0.30) * 2.4).clamp(0.35, 1.75);
        let mut cible = j.pos + vers(j.lacet) * 1.2 + Vector::new(0.0, haut, 0.0);
        // près de la charrette, on lève l'objet par-dessus la ridelle avant de l'avancer
        let ici = self.phys.bodies[self.objets[i].corps].translation();
        let (q, qi) = (self.char_pose.inverse_transform_point(cible), self.char_pose.inverse_transform_point(ici));
        let demi = self.objets[i].m.demi[1];
        if !self.renverse && q.x.abs() < 0.9 && q.z.abs() < 1.25 && !(qi.x.abs() < 0.6 && qi.z.abs() < 0.9) {
            let passe = self.char_pose.translation.y + 0.42 + demi + 0.24;
            cible.y = cible.y.max(passe);
            if ici.y < passe - 0.10 { cible.x = ici.x; cible.z = ici.z; }
        }
        let tour = tourne_y(j.lacet + self.tour_tenu);
        let b = &mut self.phys.bodies[self.objets[i].corps];
        let e = cible - b.translation();
        if e.length() > 2.6 { self.tenu = None; return; }
        let max = 3.2 * (26.0 / self.objets[i].m.masse).clamp(0.55, 1.0);
        // bras humains : une force limitée, pour ne pas renverser la charrette en y posant une caisse
        let m = self.objets[i].m.masse;
        let imp = ((e * 9.0).clamp_length_max(max) - b.linvel()) * m + Vector::new(0.0, m * 9.81 * DT, 0.0);
        b.apply_impulse(imp.clamp_length_max((m * 9.81 + 260.0) * DT), true);
        let mut q = tour * b.rotation().inverse();
        if q.w < 0.0 { q = -q; }
        b.set_angvel(Vector::new(q.x, q.y, q.z) * 12.0, true);
    }

    // ---- un pas de temps ----
    pub fn pas(&mut self, e: &Entrees) {
        self.temps += DT;
        self.recentre();
        self.charge_terrain();
        self.joueur.avant = self.joueur.pos; self.maur.avant = self.maur.pos;
        self.char_avant = self.char_pose;
        for o in &mut self.objets { o.avant = o.maintenant; }
        if let Some(m) = &mut self.message { m.1 -= DT; if m.1 < 0.0 { self.message = None; } }
        self.tangage = e.tangage;
        self.tour_tenu += e.tourner * DT * 2.0;
        if e.action { self.action(); }
        if e.corde { self.noue(); }
        if let Some(c) = e.choix { self.recit.choisit(c); }
        if e.auto { self.auto = !self.auto; }

        if !self.provisoire.0.is_empty() {
            self.provisoire.1 -= DT;
            if self.provisoire.1 < 0.0 { for j in std::mem::take(&mut self.provisoire.0) { self.phys.remove_impulse_joint(j); } }
        }
        let vj = self.marche(e);
        self.porte();
        let h = DT / SOUS_PAS as f32;
        for _ in 0..SOUS_PAS {
            self.forces_charrette(h);
            if self.tire { self.tire_charrette(h, vj, e.effort); self.depose = 1.3; }
            else if self.depose > 0.0 { self.depose_charrette(h); }
            self.phys.step();
        }
        self.apres_physique();
        self.suit_maur();
        self.histoire();
    }
    fn marche(&mut self, e: &Entrees) -> Vector {
        let mut dir = vers(e.lacet) * e.avant + Vector::new(e.lacet.cos(), 0.0, -e.lacet.sin()) * e.droite;
        if e.avant < -0.1 { self.auto = false; }
        if self.auto && dir.length() < 0.1 && self.tenu.is_none() {
            let p = self.au_sol(self.distance() + 5.0, 0.0) - self.joueur.pos;
            dir = Vector::new(p.x, 0.0, p.z).normalize_or_zero();
        }
        if self.assis || self.fini { dir = Vector::ZERO; self.auto = false; }
        let dir = dir.clamp_length_max(1.0);
        let bouge = dir.length() > 0.05;
        let (h, n) = self.sol(self.joueur.pos);
        let (x, z) = self.global(self.joueur.pos);
        let mut vit = if self.tire {
            let base = if e.effort { 1.55 } else { 1.30 };
            base - 0.22 * (self.charge_totale() / 190.0).min(1.3) - 0.28 * (self.effort - 0.25).clamp(0.0, 1.0)
        } else if let Some(i) = self.tenu { 1.7 - 0.02 * self.objets[i].m.masse }
        else if e.effort && self.souffle > 0.02 { 3.6 } else { 1.75 };
        let montee = if bouge { -(n.x * dir.x + n.z * dir.z) / n.y } else { 0.0 };
        if !self.tire { vit *= (1.0 - 0.9 * montee.clamp(-0.2, 0.9)).max(0.12); }
        vit *= 1.0 - 0.35 * boue(x, z) as f32 * if self.tire { 0.3 } else { 1.0 };
        vit *= 1.0 - (sous_eau(z, h as f64) as f32 * 0.8).min(0.45);
        // le souffle
        if e.effort && bouge { self.souffle = (self.souffle - DT * if self.tire { 0.055 } else { 0.07 }).max(0.0); }
        else { self.souffle = (self.souffle + DT * if bouge { 0.03 } else { 0.10 }).min(1.0); }
        let vj = dir * vit;
        let mut p = self.joueur.pos + vj * DT;
        if self.tire {
            // attaché aux brancards : si la charrette ne suit pas, on ne bouge plus
            let q = self.phys.bodies[self.charrette].position().transform_point(v(BRANCARD));
            let ec = Vector::new(p.x - q.x, 0.0, p.z - q.z);
            let laisse = 0.20;
            if ec.length() > laisse { let c = q + ec * (laisse / ec.length()); p.x = c.x; p.z = c.z; }
        } else { p = self.repousse(p, 0.30, true); }
        // bords du monde : le bois se referme
        let (gx, gz) = self.global(p);
        let (d, l) = ecart(gx, gz);
        if l.abs() > 48.0 || d < -40.0 || d > D_FIN_CARTE - 30.0 || (l > 5.6 && ravin(d) > 0.5) { p = self.joueur.pos; if bouge && self.message.is_none() { self.dit(if ravin(d) > 0.5 { "Le vide." } else { "Le bois se referme. La route est derrière toi." }); } }
        p.y = self.sol(p).0;
        let reel = p - self.joueur.pos;
        let vr = Vector::new(reel.x, 0.0, reel.z).length() / DT;
        self.joueur.vitesse += (vr - self.joueur.vitesse) * 0.15;
        self.joueur.phase += vr * DT;
        self.joueur.pos = p;
        let but = if self.tire { let a = self.phys.bodies[self.charrette].rotation() * -Vector::Z; (-a.x).atan2(-a.z) }
            else if self.tenu.is_some() || !bouge { e.lacet } else { (-dir.x).atan2(-dir.z) };
        self.joueur.lacet += ecart_angle(self.joueur.lacet, but) * 0.16;
        vj
    }
    /// Empêche de traverser arbres, murs et charrette.
    fn repousse(&self, mut p: Vector, r: f32, joueur: bool) -> Vector {
        let mut rond = |c: Vector, rc: f32| {
            let e = Vector::new(p.x - c.x, 0.0, p.z - c.z);
            let l = e.length();
            if l < rc + r && l > 1e-4 { p += e * ((rc + r) / l - 1.0); }
        };
        if let Some(obs) = self.obstacles.get(&self.morceau(self.joueur.pos)) {
            for o in obs { rond(self.local(o.x, 0.0, o.z), o.rayon() as f32); }
        }
        for (g, d, l, _, taille) in OUVRAGES {
            let (x, z) = lieu(*d, *l);
            let ray = match g { Ouvrage::Maison | Ouvrage::Ruine => 3.4 * taille, Ouvrage::Muraille => 5.0, Ouvrage::Tour => 4.5, Ouvrage::Puits => 1.1, Ouvrage::Feu => 0.6, Ouvrage::Charrette => 1.2, _ => 0.4 };
            if *g != Ouvrage::Porte { rond(self.local(x, 0.0, z), ray as f32); }
        }
        if joueur {
            // on contourne la marchandise posée par terre
            for (i, o) in self.objets.iter().enumerate() {
                if o.visible && !o.charge && self.tenu != Some(i) && (o.maintenant.translation.y - self.joueur.pos.y).abs() < 0.9 { rond(o.maintenant.translation, o.m.demi[0] * 0.8); }
            }
        }
        if joueur || !self.tire {
            let q = self.char_pose.inverse_transform_point(p + Vector::new(0.0, 0.6, 0.0));
            let (mx, mz) = (0.98 + r - 0.12, 1.02 + r - 0.12);
            if q.x.abs() < mx && q.z.abs() < mz && !self.renverse {
                let mut w = q;
                if mx - q.x.abs() < mz - q.z.abs() { w.x = mx * q.x.signum(); } else { w.z = mz * q.z.signum(); }
                let s = self.char_pose.transform_vector(w - q);
                p.x += s.x; p.z += s.z;
            }
        }
        p
    }
    fn apres_physique(&mut self) {
        let b = &self.phys.bodies[self.charrette];
        self.char_pose = *b.position();
        let vy = b.linvel().y;
        let cahot = (vy - self.vy).abs();
        self.vy = vy;
        self.incident -= DT;
        let haut = (self.char_pose.rotation * Vector::Y).y;
        if haut < 0.5 && !self.renverse {
            self.renverse = true;
            if self.tire { self.tire = false; self.auto = false; self.regle_pieds(); }
            self.bruits.push(Bruit::Bascule);
            self.dit("La charrette a versé.");
            self.recit.interrompt("incident_bascule");
            self.incident = 20.0;
            for i in 0..self.objets.len() { self.denoue(i); }
        }
        if haut > 0.8 { self.renverse = false; }
        let mut chute = false;
        for i in 0..self.objets.len() {
            let h = self.objets[i].corps;
            let b = &self.phys.bodies[h];
            let (p, vit) = (*b.position(), b.linvel());
            let etait = self.objets[i].dedans;
            let dans = self.dans_charrette(p.translation).is_some() && self.tenu != Some(i);
            let (_, z) = self.global(p.translation);
            let eau = sous_eau(z, p.translation.y as f64) as f32;
            let o = &mut self.objets[i];
            o.maintenant = p;
            let choc = (vit - o.v0).length();
            o.v0 = vit;
            if self.tenu != Some(i) && b.is_enabled() {
                let seuil = 2.0;
                if choc > seuil && self.temps > 1.0 {
                    if o.m.fragile > 0.0 { o.etat = (o.etat - (choc - seuil) * 0.16 * o.m.fragile).max(0.0); }
                    self.bruits.push(Bruit::Choc((choc / 4.0).min(1.0)));
                    if i == CAISSE { self.bruits.push(Bruit::Cloche((choc / 4.0).min(1.0))); }
                }
                if eau > 0.05 { o.etat = (o.etat - o.m.craint_eau * DT).max(0.0); }
            }
            o.dedans = if dans { o.dedans + DT } else { 0.0 };
            o.charge = dans;
            if etait > 2.0 && !dans && self.tenu != Some(i) { chute = true; }
        }
        if chute && self.incident <= 0.0 { self.recit.interrompt("incident_chute"); self.dit("Quelque chose est tombé."); self.incident = 25.0; }
        // la caisse de Maur sonne quand la route secoue
        if cahot > 0.10 && self.objets[CAISSE].charge && self.tire { self.bruits.push(Bruit::Cloche((cahot * 0.9).min(0.5))); }
        if cahot > 0.16 && self.tire { self.bruits.push(Bruit::Choc((cahot * 0.6).min(0.5))); }
        // les cordes s'usent quand elles travaillent
        for i in 0..self.objets.len() {
            if self.objets[i].corde.is_none() { continue; }
            // ce que la corde retient : la poussée de travers que le frottement ne suffit pas à tenir
            let a = self.phys.bodies[self.objets[i].corps].linvel() - self.objets[i].v1;
            let a = a / DT + Vector::new(0.0, 9.81, 0.0);
            self.objets[i].v1 = self.phys.bodies[self.objets[i].corps].linvel();
            let haut = self.char_pose.rotation * Vector::Y;
            let nor = a.dot(haut);
            let f = self.objets[i].m.masse * ((a - haut * nor).length() - 0.3 * nor.max(0.0)).max(0.0);
            let o = &mut self.objets[i];
            let limite = 0.0;
            let avant = o.usure;
            if self.tire && f > limite { o.usure += (f - limite) / 32000.0; }
            if avant < 0.7 && o.usure >= 0.7 && o.usure < 1.0 { self.message = Some((format!("{} : la corde s'effiloche, il faudrait la renouer.", o.m.nom), 5.0)); }
            if o.usure >= 1.0 {
                self.denoue(i);
                self.bruits.push(Bruit::Corde);
                self.dit("Une corde a lâché.");
                if self.incident <= 0.0 { self.recit.interrompt("incident_corde"); self.incident = 25.0; }
            }
        }
    }
    pub fn compagnon(&self) -> bool { self.recit.a("compagnon") }
    fn suit_maur(&mut self) {
        let but;
        let mut regarde = None;
        self.maur_pousse = false;
        if self.recit.a("maur_part") {
            but = self.au_sol(self.distance() - 60.0, 0.0);
        } else if !self.compagnon() {
            but = self.au_sol(D_RENCONTRE, -4.3);
            regarde = Some(self.joueur.pos);
        } else if self.assis {
            but = self.au_sol(D_CAMP + 1.9, -4.3);
            regarde = Some(self.au_sol(D_CAMP, -5.0));
        } else {
            let c = self.char_pose;
            let av = c.rotation * -Vector::Z;
            let dure = self.effort > 0.62 || { let p = c.translation; let (x, z) = self.global(p); boue(x, z) > 0.25 };
            if self.tire && dure {
                but = c.transform_point(Vector::new(0.0, 0.0, 1.55));
                self.maur_pousse = (self.maur.pos - but).length() < 1.4;
                regarde = Some(c.translation);
            } else if self.tire {
                // il marche à côté, côté montagne, jamais côté vide
                but = c.transform_point(Vector::new(-1.75, 0.0, -1.7));
                if self.joueur.vitesse < 0.2 { regarde = Some(self.joueur.pos); }
            } else {
                let e = self.maur.pos - self.joueur.pos;
                let l = e.length();
                but = if l > 3.2 { self.joueur.pos + e * (2.6 / l) } else { self.maur.pos };
                regarde = Some(self.joueur.pos);
            }
            let _ = av;
        }
        let e = but - self.maur.pos;
        let e = Vector::new(e.x, 0.0, e.z);
        let l = e.length();
        if l > 45.0 && self.compagnon() { self.maur.pos = self.joueur.pos - e * (12.0 / l); }
        let vit = if l > 0.15 { (l * 1.6).min(if l > 6.0 { 3.2 } else { 1.95 }) } else { 0.0 };
        let mut p = self.maur.pos + e.normalize_or_zero() * vit * DT;
        p = self.repousse(p, 0.28, false);
        p.y = self.sol(p).0;
        let r = p - self.maur.pos;
        let vr = Vector::new(r.x, 0.0, r.z).length() / DT;
        self.maur.vitesse += (vr - self.maur.vitesse) * 0.12;
        self.maur.phase += vr * DT;
        self.maur.pos = p;
        let vise = if self.maur.vitesse > 0.35 && !self.maur_pousse { Some(p + r * 1000.0) } else { regarde };
        if let Some(q) = vise {
            let w = q - p;
            if w.x.abs() + w.z.abs() > 0.05 { self.maur.lacet += ecart_angle(self.maur.lacet, (-w.x).atan2(-w.z)) * 0.09; }
        }
    }
    fn histoire(&mut self) {
        let d = self.distance();
        let dc = self.distance_charrette();
        let pose = |r: &mut Recit, m: &str, b: bool| r.pose(m, b as i32);
        let caisse = self.objets[CAISSE].maintenant.translation;
        let loin = (caisse - self.joueur.pos).length() > 45.0 && !self.objets[CAISSE].charge;
        let n = self.objets.iter().take(CAISSE).filter(|o| o.charge).count();
        pose(&mut self.recit, "caisse_chargee", self.objets[CAISSE].dedans > 1.5);
        pose(&mut self.recit, "charge_prete", n >= 3 && self.tire);
        if self.compagnon() && loin && self.recit.a("en_route") { self.recit.pose("caisse_perdue", 1); }
        if !loin && self.objets[CAISSE].charge { self.recit.pose("caisse_perdue", 0); }
        if self.camp_fait && d > D_CAMP + 30.0 { self.recit.pose("repart", 1); }
        if self.camp_fait { self.repos = (self.repos + DT / 9.0).min(1.0); }
        // pas d'histoire tant qu'on est loin de sa charrette (sauf la rencontre)
        let avec = (self.joueur.pos - self.char_pose.translation).length() < 30.0;
        let avant = self.recit.a("compagnon");
        let limite = if d > D_RENCONTRE - 12.0 { d.min(dc + 12.0) } else { d };
        if avec || !self.recit.libre() { self.recit.avance(DT, limite); }
        if !avant && self.recit.a("compagnon") { self.a_sauver = true; }
        if self.recit.a("veillee_finie") && self.assis { self.assis = false; self.a_sauver = true; self.recit.pose("veillee_finie", 0); }
        if dc > D_PORTE && !self.arrive {
            self.arrive = true;
            self.paie_finale = Some(self.paie());
            self.recit.pose("arrive", 1);
            if self.tire { self.tire = false; self.auto = false; self.regle_pieds(); }
        }
        if self.recit.a("fin") { self.fini = true; }
    }
    /// L'heure du voyage : 0 = aube, 1 = nuit. Elle avance avec la route, puis au feu de camp.
    pub fn heure(&self) -> f32 {
        let d = self.distance() as f32;
        let jour = (d / D_CAMP as f32).clamp(0.0, 1.0) * 0.72;
        if self.camp_fait { 0.72 + 0.28 * self.repos } else { jour + ((d - 1525.0) / 260.0).clamp(0.0, 1.0) * 0.28 }
    }
    pub fn paie(&self) -> (i32, i32, usize) {
        if let Some(p) = self.paie_finale { return p; }
        let mut s = 0; let mut max = 0; let mut n = 0;
        for o in self.objets.iter().take(CAISSE) { max += o.m.prix; if o.charge { n += 1; s += (o.m.prix as f32 * o.etat).round() as i32; } }
        (s, max, n)
    }
    /// Ce que ferait le bouton d'action, en un mot (commandes tactiles).
    pub fn geste(&self) -> Option<&'static str> {
        if self.fini { return None; }
        if self.assis { return self.recit.libre().then_some("Se lever"); }
        if self.tenu.is_some() { return Some("Poser"); }
        if self.tire { return Some("Lâcher"); }
        match self.cible() { Cible::Objet(_) => Some("Prendre"), Cible::Brancards => Some("Tirer"), Cible::Redresser => Some("Redresser"), Cible::Feu => Some("S'asseoir"), Cible::Rien => None }
    }
    pub fn geste_corde(&self) -> Option<&'static str> {
        match self.cible() { Cible::Objet(i) if self.objets[i].corde.is_some() => Some("Défaire"), Cible::Objet(i) if self.objets[i].charge => Some("Arrimer"), _ => None }
    }
    pub fn invite_court(&self) -> Option<String> {
        if let Some(i) = self.tenu { return Some(format!("{} ({:.0} kg)", self.objets[i].m.nom, self.objets[i].m.masse)); }
        let Cible::Objet(i) = self.cible() else { return None };
        let o = &self.objets[i];
        let mut s = o.m.nom.to_string();
        if o.m.prix > 0 { s += &format!(", {}", etat(o.etat)); }
        if o.charge && o.corde.is_none() { s += &format!("  ({} cordes)", CORDES_MAX - self.cordes()); }
        Some(s)
    }
    pub fn invite(&self) -> Option<String> {
        if self.fini { return None; }
        if self.assis { return self.recit.libre().then(|| "E  reprendre la route".into()); }
        if let Some(i) = self.tenu { return Some(format!("{} ({:.0} kg)     E  poser     R  tourner     souris  hauteur", self.objets[i].m.nom, self.objets[i].m.masse)); }
        if self.tire {
            return (self.joueur.vitesse < 0.1 && !self.auto && self.temps < 400.0 && self.distance() < 60.0).then(|| "Z  avancer     Espace  marche automatique     Maj  forcer     E  lâcher".into());
        }
        match self.cible() {
            Cible::Objet(i) => {
                let o = &self.objets[i];
                let etat = if o.m.prix == 0 { String::new() } else { format!(", {}", etat(o.etat)) };
                let c = if o.corde.is_some() { "     F  défaire la corde".into() } else if o.charge { format!("     F  arrimer ({} cordes)", CORDES_MAX - self.cordes()) } else { String::new() };
                Some(format!("{}{etat}     E  prendre{c}", o.m.nom))
            }
            Cible::Brancards => Some("E  prendre les brancards".into()),
            Cible::Redresser => Some("E  redresser la charrette".into()),
            Cible::Feu => Some("E  s'asseoir près du feu".into()),
            Cible::Rien => None,
        }
    }
    pub fn objectif(&self) -> String {
        let n = self.objets.iter().take(CAISSE).filter(|o| o.charge).count();
        let r = (D_PORTE - self.distance_charrette()).max(0.0);
        let reste = if r < 950.0 { format!("{} m", ((r / 50.0).ceil() * 50.0) as i32) } else { format!("{:.1} km", r / 1000.0).replace('.', ",") };
        if self.fini || self.arrive { String::new() }
        else if self.renverse { "Redresser la charrette".into() }
        else if self.recit.a("aide") && !self.recit.a("en_route") { "Charger la caisse de l'homme".into() }
        else if self.distance_charrette() < 30.0 && !self.tire { format!("Charger la charrette  ({n} sur 6)\nLourd en bas, fragile à l'abri.") }
        else { format!("Porter la marchandise à Haute-Garde\n{reste}") }
    }

    // ---- sauvegarde ----
    pub fn sauver(&self) -> String {
        let mut s = format!("longue-route 1\nd {}\ncamp {}\ntemps {}\n", self.distance_charrette(), self.camp_fait as i32, self.temps);
        for (i, o) in self.objets.iter().enumerate() {
            if !o.charge { s += &format!("o {i} {} perdu\n", o.etat); continue; }
            let q = self.char_pose.inv_mul(&o.maintenant);
            let (t, r) = (q.translation, q.rotation);
            s += &format!("o {i} {} {} {} {} {} {} {} {} {} {}\n", o.etat, o.corde.is_some() as i32, o.usure, t.x, t.y, t.z, r.x, r.y, r.z, r.w);
        }
        for (k, n) in &self.recit.marques { s += &format!("m {k} {n}\n"); }
        for j in &self.recit.jouees { s += &format!("j {j}\n"); }
        s
    }
    pub fn charger(&mut self, s: &str) -> Option<()> {
        let mut l = s.lines();
        if l.next()? != "longue-route 1" { return None; }
        let mut d = 4.0;
        let mut objets = vec![];
        for li in l {
            let m: Vec<&str> = li.split_whitespace().collect();
            match *m.first()? {
                "d" => d = m.get(1)?.parse().ok()?,
                "camp" => { self.camp_fait = m.get(1)? == &"1"; self.repos = self.camp_fait as i32 as f32; }
                "temps" => self.temps = m.get(1)?.parse().ok()?,
                "o" => {
                    let i: usize = m.get(1)?.parse().ok()?;
                    if i >= self.objets.len() { return None; }
                    if m.get(3)? == &"perdu" { objets.push((i, vec![m[2].parse().ok()?])); continue; }
                    let f: Vec<f32> = m[2..].iter().map(|x| x.parse().ok()).collect::<Option<_>>()?;
                    if f.len() != 10 { return None; }
                    objets.push((i, f));
                }
                "m" => self.recit.pose(m.get(1)?, m.get(2)?.parse().ok()?),
                "j" => self.recit.jouees.push(m.get(1)?.to_string()),
                _ => {}
            }
        }
        let d = d.clamp(0.0, D_PORTE);
        self.tire = false;
        self.joueur.pos = self.au_sol(d, 2.2);
        self.recentre();
        self.place_charrette(d);
        let p = self.au_sol(d + 1.0, 2.2);
        self.joueur.pos = p; self.joueur.avant = p; self.joueur.lacet = Self::lacet_sentier(d);
        if self.compagnon() { let p = self.au_sol(d + 2.0, -2.0); self.maur.pos = p; self.maur.avant = p; }
        self.charge_terrain();
        for (i, f) in objets {
            self.objets[i].etat = f[0];
            if f.len() == 1 {
                // resté sur la route ; la caisse de Maur, elle, l'attend toujours à la rencontre
                if d > 40.0 && !(i == CAISSE && !self.recit.a("compagnon")) { self.objets[i].visible = i == CAISSE; if i != CAISSE { let q = self.au_sol(d - 70.0, 0.0); self.met_objet(i, Pose::from_translation(q)); } }
                continue;
            }
            let q = Pose::from_parts(Vector::new(f[3], f[4], f[5]), Rotation::from_xyzw(f[6], f[7], f[8], f[9]).normalize());
            let p = self.char_pose * q;
            self.met_objet(i, p);
            self.objets[i].charge = true;
            // le temps que la charrette se pose, tout tient en place
            self.attache(i);
            if f[1] > 0.5 { self.objets[i].usure = f[2]; } else if let Some(j) = self.objets[i].corde.take() { self.provisoire.0.push(j); }
        }
        self.provisoire.1 = 1.5;
        Some(())
    }
    /// Pour les essais : pose les objets donnés dans la charrette, bien rangés.
    pub fn range(&mut self, quoi: &[usize], cordes: bool) {
        let places = [[0.20, 0.23, 0.62], [0.20, 0.58, 0.62], [-0.32, 0.41, -0.62], [0.30, 0.24, -0.62], [-0.38, 0.33, 0.60], [-0.35, 0.51, 0.0], [0.26, 0.32, 0.05]];
        for &i in quoi {
            let p = self.char_pose * Pose::from_parts(v(places[i]), Rotation::IDENTITY);
            self.met_objet(i, p);
            self.objets[i].charge = true;
        }
        if cordes { for i in [2, 4, 6, 5] { if quoi.contains(&i) && self.objets[i].corde.is_none() { self.attache(i); } } }
    }
}
pub fn etat(e: f32) -> &'static str {
    if e > 0.95 { "intact" } else if e > 0.75 { "un peu abîmé" } else if e > 0.45 { "abîmé" } else if e > 0.1 { "très abîmé" } else { "perdu" }
}

