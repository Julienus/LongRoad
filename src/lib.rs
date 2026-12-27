//! La Longue Route — affichage, commandes et interface. Les règles du jeu sont dans `coeur/`.
mod interface;
mod maillage;
mod son;
mod tactile;

use bevy::audio::Volume;
use bevy::camera::visibility::NoFrustumCulling;
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll, MouseScrollUnit};
use bevy::light::{CascadeShadowConfigBuilder, NotShadowCaster};
use bevy::post_process::bloom::Bloom;
use bevy::prelude::*;
use bevy::window::{CursorGrabMode, CursorOptions, PresentMode};
use coeur::monde::*;
use coeur::terrain as ter;
use maillage::{t, teinte};
use std::collections::HashMap;
use tactile::{Tactile, Touche};

const HISTOIRE: &str = include_str!("../assets/histoire/voyage1.txt");

#[derive(PartialEq, Clone, Copy, Debug)]
pub enum Etat { Titre, Jeu, Pause, Fin }
#[derive(Resource)]
pub struct Jeu {
    pub m: Monde, pub etat: Etat, pub avertit: Option<String>, pub sauvegarde: bool,
    entrees: Entrees, reste: f32, pub a: f32, fondu: f32,
}
#[derive(Resource)]
struct Vue { lacet: f32, tangage: f32, zoom: f32, repos: f32, point: Vec3 }
#[derive(Resource)]
struct Palette { mat: Handle<StandardMaterial>, vif: Handle<StandardMaterial>, lueur: Handle<StandardMaterial>, loin: [Handle<StandardMaterial>; 3], dome: Handle<Mesh> }
#[derive(Resource, Default)]
struct Paysage { faits: HashMap<(i32, i32), Entity>, heure: f32 }

#[derive(Component)] struct Ancre { x: f64, y: f64, z: f64 }
#[derive(Component)] struct Suit(f32);
#[derive(Component)] struct Soleil;
#[derive(Component)] struct PieceCharrette;
#[derive(Component)] struct Roue;
#[derive(Component)] struct Pied;
#[derive(Component)] struct Lanterne;
#[derive(Component)] struct VueObjet(usize);
#[derive(Component)] struct Corde(usize, usize);
#[derive(Component)] struct Perso(bool);
#[derive(Component)] struct Membre { maur: bool, qui: u8, cote: f32 }
#[derive(Component)] struct Flamme(f32);
#[derive(Component)] struct LumiereFeu;
#[derive(Component)] struct TourLoin;
#[derive(Component)] struct Flocon(u32);

fn v(p: coeur::Vector) -> Vec3 { Vec3::new(p.x, p.y, p.z) }
fn q(r: coeur::Rotation) -> Quat { Quat::from_xyzw(r.x, r.y, r.z, r.w) }
fn tr(p: coeur::Pose) -> Transform { Transform::from_translation(v(p.translation)).with_rotation(q(p.rotation)) }

/// Réglages allégés pour téléphone.
fn mobile() -> bool { cfg!(target_os = "android") || std::env::var("LR_MOBILE").is_ok() }

#[cfg(target_os = "android")]
pub fn dossier() -> std::path::PathBuf {
    bevy::android::ANDROID_APP.get().and_then(|a| a.internal_data_path()).unwrap_or_default()
}
#[cfg(not(target_os = "android"))]
pub fn dossier() -> std::path::PathBuf {
    std::env::current_exe().ok().and_then(|p| p.parent().map(|p| p.to_path_buf())).unwrap_or_default()
}
fn neuf() -> (Monde, Option<String>) {
    let f = dossier().join("histoire/voyage1.txt");
    if let Ok(s) = std::fs::read_to_string(&f) {
        match Monde::nouveau(&s) { Ok(m) => return (m, None), Err(e) => return (Monde::nouveau(HISTOIRE).expect("histoire d'origine"), Some(e)) }
    }
    (Monde::nouveau(HISTOIRE).expect("histoire d'origine"), None)
}
fn fichier() -> std::path::PathBuf { dossier().join("sauvegarde.txt") }

#[bevy_main]
fn main() { lance(); }

pub fn lance() {
    let (m, avertit) = neuf();
    let essai = std::env::var("LR_ESSAI").is_ok();
    let mut app = App::new();
    app.add_plugins(DefaultPlugins.set(WindowPlugin {
        primary_window: Some(Window { title: "La Longue Route".into(), resolution: if essai && mobile() { (1200, 540).into() } else if essai { (1280, 720).into() } else { (1600, 900).into() }, present_mode: PresentMode::AutoVsync, mode: if cfg!(target_os = "android") { bevy::window::WindowMode::BorderlessFullscreen(MonitorSelection::Primary) } else { bevy::window::WindowMode::Windowed }, ..default() }),
        ..default()
    }))
    .insert_resource(ClearColor(Color::BLACK))
    .insert_resource(Jeu { m, etat: Etat::Titre, avertit, sauvegarde: fichier().exists(), entrees: default(), reste: 0.0, a: 1.0, fondu: 0.0 })
    .insert_resource(Vue { lacet: 0.35, tangage: -0.12, zoom: 6.4, repos: 9.0, point: Vec3::ZERO })
    .init_resource::<Paysage>()
    .insert_resource(Tactile::nouveau(mobile()))
    .add_systems(Startup, (installe, son::installe, interface::installe, tactile::installe))
    .add_systems(Update, (veille, tactile::lis, commandes, avance, paysage, scene, marcheurs, camera, ambiance, bruits, interface::affiche, tactile::affiche).chain());
    if mobile() { app.insert_resource(bevy::light::DirectionalLightShadowMap { size: 1024 }); }
    if std::env::var("LR_ESSAI").is_ok_and(|v| v == "doigts") { app.add_systems(PreUpdate, essai::doigts.before(bevy::input::InputSystems)); }
    else if essai { app.add_systems(Update, essai::photos.after(interface::affiche)); }
    app.run();
}

/// Appel, écran éteint, changement d'application : le jeu se met en pause.
fn veille(mut e: MessageReader<bevy::window::AppLifecycle>, mut jeu: ResMut<Jeu>) {
    for x in e.read() { if matches!(x, bevy::window::AppLifecycle::WillSuspend) && jeu.etat == Etat::Jeu { jeu.etat = Etat::Pause; } }
}
fn installe(mut c: Commands, mut me: ResMut<Assets<Mesh>>, mut ma: ResMut<Assets<StandardMaterial>>) {
    let mat = ma.add(StandardMaterial { perceptual_roughness: 0.96, reflectance: 0.12, ..default() });
    let vif = ma.add(StandardMaterial { perceptual_roughness: 0.9, reflectance: 0.12, emissive: LinearRgba::rgb(10.0, 6.5, 3.2), ..default() });
    let lueur = ma.add(StandardMaterial { unlit: true, ..default() });
    let loin = [0, 1, 2].map(|_| ma.add(StandardMaterial { unlit: true, fog_enabled: false, ..default() }));
    let fond = ma.add(StandardMaterial { unlit: true, fog_enabled: false, ..default() });
    let dome = me.add(maillage::dome());

    let cam = c.spawn((Camera3d::default(), Projection::Perspective(PerspectiveProjection { fov: 0.93, far: 3000.0, near: 0.08, ..default() }),
        Tonemapping::TonyMcMapface, Msaa::Sample4, DistanceFog::default(), Transform::default())).id();
    if !mobile() { c.entity(cam).insert(Bloom { intensity: 0.13, ..Bloom::NATURAL }); }
    c.spawn((Soleil, DirectionalLight { shadow_maps_enabled: true, ..default() }, Transform::default(),
        CascadeShadowConfigBuilder { num_cascades: if mobile() { 2 } else { 3 }, first_cascade_far_bound: 9.0, maximum_distance: if mobile() { 45.0 } else { 85.0 }, ..default() }.build()));

    // ciel et lointains
    c.spawn((Suit(0.0), Mesh3d(dome.clone()), MeshMaterial3d(fond), Transform::from_scale(Vec3::splat(2600.0)), NotShadowCaster, NoFrustumCulling));
    for (k, (r, h)) in [(1500.0, 330.0), (900.0, 150.0)].into_iter().enumerate() {
        c.spawn((Suit(-0.0), Mesh3d(me.add(maillage::cretes(r, h, k as i64 + 4))), MeshMaterial3d(loin[k].clone()), Transform::default(), NotShadowCaster, NoFrustumCulling));
    }
    c.spawn((TourLoin, Mesh3d(me.add(maillage::silhouette_tour())), MeshMaterial3d(loin[2].clone()), Transform::default(), NotShadowCaster, NoFrustumCulling));

    // eau du gué
    let (x, z) = ter::lieu(ter::D_GUE, 0.0);
    let eau = ma.add(StandardMaterial { base_color: Color::srgba(0.7, 0.75, 0.8, 0.80), perceptual_roughness: 0.42, reflectance: 0.22, alpha_mode: AlphaMode::Blend, ..default() });
    c.spawn((Ancre { x, y: ter::NIVEAU_EAU, z }, Mesh3d(me.add(maillage::eau())), MeshMaterial3d(eau), Transform::default(), NotShadowCaster));

    // bâtiments
    for (g, d, l, tour, taille) in ter::OUVRAGES {
        let (x, z) = ter::lieu(*d, *l);
        let y = ter::sol(x, z).0;
        let (m, feu) = maillage::ouvrage(*g);
        let tf = Transform::from_rotation(Quat::from_rotation_y(*tour as f32)).with_scale(Vec3::splat(*taille as f32));
        let e = c.spawn((Ancre { x, y, z }, Mesh3d(me.add(m)), MeshMaterial3d(mat.clone()), tf)).id();
        if let Some(f) = feu { let f = c.spawn((Mesh3d(me.add(f)), MeshMaterial3d(lueur.clone()), Transform::default(), NotShadowCaster)).id(); c.entity(e).add_child(f); }
        if *g == ter::Ouvrage::Maison { c.spawn((Ancre { x, y: y + 1.8, z }, PointLight { color: Color::srgb(1.0, 0.55, 0.25), intensity: 45_000.0, range: 11.0, ..default() }, Transform::default())); }
        if *g == ter::Ouvrage::Porte { for s in [-2.4f64, 2.4] { c.spawn((Ancre { x: x + s, y: y + 3.0, z: z + 2.2 }, PointLight { color: Color::srgb(1.0, 0.5, 0.2), intensity: 160_000.0, range: 20.0, ..default() }, Transform::default())); } }
        if *g == ter::Ouvrage::Feu {
            c.spawn((LumiereFeu, Ancre { x, y: y + 0.75, z }, PointLight { color: Color::srgb(1.0, 0.47, 0.17), intensity: 200_000.0, range: 24.0, shadow_maps_enabled: !mobile(), ..default() }, Transform::default()));
            for k in 0..5 { let a = k as f64 * 1.3; c.spawn((Flamme(k as f32), Ancre { x: x + 0.14 * a.cos(), y: y + 0.1, z: z + 0.14 * a.sin() }, Mesh3d(me.add(maillage::flamme())), MeshMaterial3d(lueur.clone()), Transform::default(), NotShadowCaster)); }
        }
    }
    // charrette
    let corps = c.spawn((PieceCharrette, Mesh3d(me.add(maillage::charrette())), MeshMaterial3d(mat.clone()), Transform::default())).id();
    let roue = me.add(maillage::mesh_roue());
    for s in [1.0f32, -1.0] { let r = c.spawn((Roue, Mesh3d(roue.clone()), MeshMaterial3d(mat.clone()), t(ROUE[0] * s, ROUE[1], ROUE[2]))).id(); c.entity(corps).add_child(r); }
    let p = c.spawn((Pied, Mesh3d(me.add(maillage::pied_charrette())), MeshMaterial3d(mat.clone()), t(0.0, -0.02, -0.85))).id();
    let l = c.spawn((Mesh3d(me.add(maillage::lanterne())), MeshMaterial3d(lueur.clone()), t(0.80, 1.02, -0.9), NotShadowCaster)).id();
    let l2 = c.spawn((Lanterne, PointLight { color: Color::srgb(1.0, 0.58, 0.27), intensity: 0.0, range: 17.0, shadow_maps_enabled: false, ..default() }, t(0.95, 1.05, -0.95))).id();
    c.entity(corps).add_children(&[p, l, l2]);
    for i in 0..MARCHANDISE.len() { c.spawn((VueObjet(i), Mesh3d(me.add(maillage::objet(i))), MeshMaterial3d(mat.clone()), Transform::default())); }
    let cube = me.add(maillage::cube());
    let chanvre = ma.add(StandardMaterial { base_color: Color::srgb(0.62, 0.52, 0.36), perceptual_roughness: 1.0, reflectance: 0.05, ..default() });
    for i in 0..MARCHANDISE.len() { for k in 0..3 { c.spawn((Corde(i, k), Mesh3d(cube.clone()), MeshMaterial3d(chanvre.clone()), Transform::default(), Visibility::Hidden)); } }
    // marcheurs
    for maur in [false, true] {
        let [b, h, a, j] = if maur { maillage::personnage(0x4d4436, 0xa58670, true) } else { maillage::personnage(0x2c3440, 0xa9836a, false) };
        let (b, h, a, j) = (me.add(b), me.add(h), me.add(a), me.add(j));
        let r = c.spawn((Perso(maur), Transform::default(), Visibility::default())).id();
        for (qui, cote, g) in [(0u8, 0.0f32, b), (1, 0.0, h), (2, -1.0, a.clone()), (2, 1.0, a), (3, -1.0, j.clone()), (3, 1.0, j)] {
            let e = c.spawn((Membre { maur, qui, cote }, Mesh3d(g), MeshMaterial3d(mat.clone()), Transform::default())).id();
            c.entity(r).add_child(e);
        }
    }
    let fl = me.add(maillage::flocon());
    for i in 0..220 { c.spawn((Flocon(i), Mesh3d(fl.clone()), MeshMaterial3d(lueur.clone()), Transform::default(), Visibility::Hidden, NotShadowCaster)); }
    c.insert_resource(Palette { mat, vif, lueur, loin, dome });
}

fn commandes(mut jeu: ResMut<Jeu>, mut vue: ResMut<Vue>, k: Res<ButtonInput<KeyCode>>, b: Res<ButtonInput<MouseButton>>, souris: Res<AccumulatedMouseMotion>, molette: Res<AccumulatedMouseScroll>,
    mut curseur: Single<&mut CursorOptions>, temps: Res<Time>, mut sortie: MessageWriter<AppExit>, doigts: Res<Tactile>) {
    let dt = temps.delta_secs();
    let ok = k.just_pressed(KeyCode::Enter) || k.just_pressed(KeyCode::NumpadEnter) || doigts.appui(Touche::Partir);
    match jeu.etat {
        Etat::Titre => {
            if ok { jeu.etat = Etat::Jeu; vue.lacet = 0.3; vue.tangage = -0.2; }
            else if (k.just_pressed(KeyCode::KeyC) || doigts.appui(Touche::Reprendre)) && jeu.sauvegarde {
                let (mut m, av) = neuf();
                if std::fs::read_to_string(fichier()).ok().and_then(|s| m.charger(&s)).is_some() {
                    vue.lacet = m.joueur.lacet; jeu.m = m; jeu.avertit = av; jeu.etat = Etat::Jeu;
                } else { jeu.sauvegarde = false; jeu.avertit = Some("La sauvegarde est illisible.".into()); }
            } else if k.just_pressed(KeyCode::Escape) { sortie.write(AppExit::Success); }
        }
        Etat::Jeu => { if k.just_pressed(KeyCode::Escape) || k.just_pressed(KeyCode::BrowserBack) || doigts.appui(Touche::Pause) { jeu.etat = Etat::Pause; } }
        Etat::Pause => {
            if ok || k.just_pressed(KeyCode::Escape) || (b.just_pressed(MouseButton::Left) && !doigts.actif) { jeu.etat = Etat::Jeu; }
            else if k.just_pressed(KeyCode::F10) { sortie.write(AppExit::Success); }
        }
        Etat::Fin => if ok { let (m, av) = neuf(); jeu.m = m; jeu.avertit = av; jeu.etat = Etat::Titre; jeu.fondu = 0.0; jeu.sauvegarde = fichier().exists(); vue.lacet = 0.35; vue.tangage = -0.12; }
    }
    let libre = jeu.etat != Etat::Jeu || doigts.actif;
    let (g, vis) = if libre { (CursorGrabMode::None, true) } else { (CursorGrabMode::Locked, false) };
    if curseur.visible != vis { curseur.grab_mode = g; curseur.visible = vis; }
    if jeu.etat != Etat::Jeu { return; }

    let mut dm = if doigts.actif { doigts.regard } else { souris.delta * 0.0023 };
    for (t, d) in [(KeyCode::ArrowLeft, Vec2::new(-1.0, 0.0)), (KeyCode::ArrowRight, Vec2::X), (KeyCode::ArrowUp, Vec2::new(0.0, -0.6)), (KeyCode::ArrowDown, Vec2::new(0.0, 0.6))] { if k.pressed(t) { dm += d * dt * 1.6; } }
    if dm.length() > 0.0005 { vue.repos = 0.0; } else { vue.repos += dt; }
    vue.lacet -= dm.x;
    vue.tangage = (vue.tangage - dm.y).clamp(-1.1, 0.55);
    let cran = molette.delta.y * if molette.unit == MouseScrollUnit::Pixel { 0.01 } else { 1.0 };
    vue.zoom = (vue.zoom * (1.0 - cran * 0.1)).clamp(2.4, 12.0);
    let axe = |a, b| k.pressed(b) as i32 as f32 - k.pressed(a) as i32 as f32;
    let e = &mut jeu.entrees;
    e.avant = axe(KeyCode::KeyS, KeyCode::KeyW) - doigts.marche.y;
    e.droite = axe(KeyCode::KeyA, KeyCode::KeyD) + doigts.marche.x;
    e.lacet = vue.lacet; e.tangage = vue.tangage;
    e.effort = k.pressed(KeyCode::ShiftLeft) || k.pressed(KeyCode::ShiftRight) || doigts.tenu(Touche::Forcer);
    e.tourner = (k.pressed(KeyCode::KeyR) || doigts.tenu(Touche::Tourner)) as i32 as f32;
    e.action |= k.just_pressed(KeyCode::KeyE) || doigts.appui(Touche::Action);
    e.corde |= k.just_pressed(KeyCode::KeyF) || doigts.appui(Touche::Corde);
    e.auto |= k.just_pressed(KeyCode::Space) || doigts.appui(Touche::Auto);
    for (i, (a, b)) in [(KeyCode::Digit1, KeyCode::Numpad1), (KeyCode::Digit2, KeyCode::Numpad2), (KeyCode::Digit3, KeyCode::Numpad3)].into_iter().enumerate() {
        if k.just_pressed(a) || k.just_pressed(b) || doigts.appui(Touche::Choix(i)) { e.choix = Some(i); }
    }
}
fn avance(mut jeu: ResMut<Jeu>, mut vue: ResMut<Vue>, temps: Res<Time>) {
    if !matches!(jeu.etat, Etat::Jeu | Etat::Fin) { return; }
    let jeu = &mut *jeu;
    jeu.reste += temps.delta_secs().min(0.1);
    while jeu.reste >= DT {
        jeu.reste -= DT;
        let avant = jeu.m.origine;
        jeu.m.pas(&jeu.entrees);
        let o = jeu.m.origine;
        vue.point -= Vec3::new((o.0 - avant.0) as f32, 0.0, (o.1 - avant.1) as f32);
        let e = &mut jeu.entrees;
        (e.action, e.corde, e.auto, e.choix) = (false, false, false, None);
    }
    jeu.a = jeu.reste / DT;
    if jeu.m.a_sauver { jeu.m.a_sauver = false; if std::fs::write(fichier(), jeu.m.sauver()).is_ok() { jeu.sauvegarde = true; jeu.m.dit("Voyage enregistré."); } }
    if jeu.m.fini && jeu.etat == Etat::Jeu { jeu.fondu += temps.delta_secs(); if jeu.fondu > 2.0 { jeu.etat = Etat::Fin; let _ = std::fs::remove_file(fichier()); } }
    // en marche automatique, la vue suit doucement la route
    if vue.repos > 2.5 && (jeu.m.auto || jeu.m.tire) && jeu.m.joueur.vitesse > 0.3 {
        let mut e = (jeu.m.joueur.lacet - vue.lacet) % std::f32::consts::TAU;
        if e > std::f32::consts::PI { e -= std::f32::consts::TAU; } if e < -std::f32::consts::PI { e += std::f32::consts::TAU; }
        vue.lacet += e * (1.0 - (-temps.delta_secs() * 0.55).exp());
    }
}
fn paysage(mut c: Commands, jeu: Res<Jeu>, mut p: ResMut<Paysage>, pal: Res<Palette>, mut me: ResMut<Assets<Mesh>>, mut ancres: Query<(&Ancre, &mut Transform)>) {
    let (x, z) = jeu.m.global(jeu.m.joueur.pos);
    let k = |a: f64| (a / ter::MORCEAU).floor() as i32;
    let (ci, cj) = (k(x), k(z));
    let r = if mobile() { 3 } else { 4 };
    let vieux: Vec<_> = p.faits.keys().filter(|(i, j)| (i - ci).abs() > r + 1 || (j - cj).abs() > r + 1).copied().collect();
    for q in vieux { let e = p.faits.remove(&q).unwrap(); c.entity(e).despawn(); }
    let mut a_faire: Vec<(i32, i32)> = vec![];
    for i in -r..=r { for j in -r..=r {
        let q = (ci + i, cj + j);
        if i * i + j * j > r * r + 2 || p.faits.contains_key(&q) { continue; }
        let m = |a: i32| (a as f64 + 0.5) * ter::MORCEAU;
        if ter::ecart(m(q.0), m(q.1)).1.abs() > 165.0 { continue; }
        a_faire.push(q);
    } }
    a_faire.sort_by_key(|q| (q.0 - ci).pow(2) + (q.1 - cj).pow(2));
    let budget = if p.faits.len() < 20 { 99 } else { 1 };
    for q in a_faire.into_iter().take(budget) {
        let e = c.spawn((Ancre { x: q.0 as f64 * ter::MORCEAU, y: 0.0, z: q.1 as f64 * ter::MORCEAU }, Mesh3d(me.add(maillage::morceau(q.0, q.1))), MeshMaterial3d(pal.mat.clone()),
            Transform::from_translation(v(jeu.m.local(q.0 as f64 * ter::MORCEAU, 0.0, q.1 as f64 * ter::MORCEAU))))).id();
        p.faits.insert(q, e);
    }
    for (a, mut t) in &mut ancres { t.translation = v(jeu.m.local(a.x, a.y, a.z)); }
}
fn scene(jeu: Res<Jeu>, pal: Res<Palette>, temps: Res<Time>,
    mut car: Single<&mut Transform, (With<PieceCharrette>, Without<Roue>, Without<Pied>)>, mut roues: Query<&mut Transform, With<Roue>>, mut pied: Single<&mut Transform, (With<Pied>, Without<Roue>)>,
    mut objets: Query<(&VueObjet, &mut Transform, &mut Visibility, &mut MeshMaterial3d<StandardMaterial>), (Without<Roue>, Without<Pied>, Without<PieceCharrette>)>,
    mut cordes: Query<(&Corde, &mut Transform, &mut Visibility), (Without<Roue>, Without<Pied>, Without<PieceCharrette>, Without<VueObjet>)>,
    mut flammes: Query<(&Flamme, &mut Transform), (Without<Roue>, Without<Pied>, Without<PieceCharrette>, Without<VueObjet>, Without<Corde>)>, mut lum: Single<&mut PointLight, With<LumiereFeu>>) {
    let m = &jeu.m;
    let tc = tr(m.vue_charrette(jeu.a));
    **car = tc;
    for mut r in &mut roues { r.rotation = Quat::from_rotation_x(m.tour_roue); }
    let but = if m.tire { Quat::from_rotation_x(1.35) } else { Quat::IDENTITY };
    pied.rotation = pied.rotation.slerp(but, 1.0 - (-temps.delta_secs() * 9.0).exp());
    let cible = if jeu.etat == Etat::Jeu { m.cible() } else { Cible::Rien };
    for (o, mut t, mut vis, mut mat) in &mut objets {
        let ob = &m.objets[o.0];
        *t = tr(ob.pose(jeu.a));
        *vis = if ob.visible { Visibility::Inherited } else { Visibility::Hidden };
        let veut = if cible == Cible::Objet(o.0) { &pal.vif } else { &pal.mat };
        if mat.0 != *veut { mat.0 = veut.clone(); }
    }
    for (Corde(i, k), mut t, mut vis) in &mut cordes {
        let ob = &m.objets[*i];
        if ob.corde.is_none() { *vis = Visibility::Hidden; continue; }
        *vis = Visibility::Inherited;
        // la corde part d'une ridelle, passe sur l'objet, et rejoint l'autre
        let p = tr(m.vue_charrette(jeu.a).inv_mul(&ob.pose(jeu.a)));
        let d = Vec3::from(ob.m.demi);
        let e = p.rotation * Vec3::X * d.x; let g = p.rotation * Vec3::Y * d.y; let h = p.rotation * Vec3::Z * d.z;
        let ex = e.x.abs() + g.x.abs() + h.x.abs(); let ey = e.y.abs() + g.y.abs() + h.y.abs();
        let s = if ob.m.forme == Forme::Jarre || ob.m.forme == Forme::Tonneau { 0.7 } else { 0.95 };
        let y = p.translation.y + ey + 0.015;
        let pts = [Vec3::new(-0.65, 0.3, p.translation.z), Vec3::new(p.translation.x - ex * s, y, p.translation.z), Vec3::new(p.translation.x + ex * s, y, p.translation.z), Vec3::new(0.65, 0.3, p.translation.z)];
        let (a, b) = (tc.transform_point(pts[*k]), tc.transform_point(pts[k + 1]));
        let l = a.distance(b);
        let gros = 0.026 * (1.0 - 0.55 * ob.usure);
        *t = Transform::from_translation((a + b) / 2.0).with_rotation(Quat::from_rotation_arc(Vec3::X, (b - a) / l.max(1e-3))).with_scale(Vec3::new(l, gros, gros));
    }
    let s = temps.elapsed_secs();
    for (f, mut t) in &mut flammes {
        let h = 0.65 + 0.3 * (s * 9.0 + f.0 * 2.1).sin() * (s * 5.3 + f.0).cos();
        t.scale = Vec3::new(0.8, h * (1.1 - 0.11 * f.0), 0.8);
        t.rotation = Quat::from_euler(EulerRot::XYZ, 0.15 * (s * 4.0 + f.0).sin(), s * 0.7 + f.0, 0.15 * (s * 5.0 + f.0).cos());
    }
    lum.intensity = 210_000.0 * (0.86 + 0.09 * (s * 11.0).sin() + 0.07 * (s * 17.3).cos());
}
fn marcheurs(jeu: Res<Jeu>, temps: Res<Time>, mut p: Query<(&Perso, &mut Transform), Without<Membre>>, mut me: Query<(&Membre, &mut Transform)>) {
    let m = &jeu.m;
    let s = temps.elapsed_secs();
    let lisse = 1.0 - (-temps.delta_secs() * 14.0).exp();
    // l'homme de la rencontre est assis sur sa pierre jusqu'à ce qu'on l'aide
    let assis_maur = (!m.recit.a("aide") && !m.compagnon()) || (m.assis && m.maur.vitesse < 0.3 && m.compagnon());
    for (q, mut t) in &mut p {
        let w = if q.0 { &m.maur } else { &m.joueur };
        t.translation = v(w.vue(jeu.a));
        t.rotation = Quat::from_rotation_y(w.lacet);
        let bas = if q.0 { assis_maur } else { m.assis };
        if bas { t.translation.y -= 0.42; }
    }
    for (b, mut t) in &mut me {
        let w = if b.maur { &m.maur } else { &m.joueur };
        let assis = if b.maur { assis_maur } else { m.assis };
        let am = (w.vitesse / 1.5).clamp(0.0, 1.25);
        let pas = w.phase * if w.vitesse > 2.4 { 3.1 } else { 4.3 };
        let effort = if b.maur { if m.maur_pousse { 0.34 } else { 0.05 } } else if m.tire { 0.12 + 0.3 * m.effort.clamp(0.0, 1.2) } else if w.vitesse > 2.4 { 0.2 } else { 0.03 };
        let bob = (pas * 2.0).sin().abs() * 0.028 * am;
        let souffle = (s * 1.7 + b.maur as i32 as f32).sin() * 0.006;
        let cible = match b.qui {
            0 => t_(0.0, 0.88 + bob + souffle, 0.0, -effort * 0.75 + if assis { 0.10 } else { 0.0 }, 0.0),
            1 => t_(0.0, 1.50 + bob + souffle - effort * 0.12, -effort * 0.42, -effort * 0.25 + if assis { -0.18 } else { 0.0 }, 0.05 * (s * 0.45).sin()),
            2 => {
                let bal = (pas).sin() * b.cote * 0.42 * am;
                let (rx, rz) = if !b.maur && m.tire { (-0.10 + effort * 0.5, 0.20 * b.cote) } else if !b.maur && m.tenu.is_some() { (1.25, -0.10 * b.cote) }
                    else if b.maur && m.maur_pousse { (1.25, 0.0) } else if assis { (0.85, -0.12 * b.cote) } else { (bal, 0.05 * b.cote) };
                t_(b.cote * 0.255, 1.44 + bob - effort * 0.08, -effort * 0.33, rx, rz)
            }
            _ => {
                let bal = -(pas).sin() * b.cote * 0.52 * am;
                if assis { t_(b.cote * 0.10, 0.86, -0.05, 1.25, 0.08 * b.cote) } else { t_(b.cote * 0.10, 0.86 + bob * 0.5 + 0.03 * bal.abs(), 0.0, bal, 0.0) }
            }
        };
        t.translation = t.translation.lerp(cible.translation, lisse);
        t.rotation = t.rotation.slerp(cible.rotation, lisse);
    }
}
fn t_(x: f32, y: f32, z: f32, rx: f32, rz: f32) -> Transform { t(x, y, z).with_rotation(Quat::from_euler(EulerRot::XYZ, rx, 0.0, rz)) }

fn camera(jeu: Res<Jeu>, mut vue: ResMut<Vue>, temps: Res<Time>, mut cam: Single<&mut Transform, With<Camera3d>>) {
    let m = &jeu.m;
    let s = temps.elapsed_secs();
    let mut but = v(m.joueur.vue(jeu.a)) + Vec3::Y * 1.45;
    let (mut lacet, mut tangage, mut dist) = (vue.lacet, vue.tangage, vue.zoom);
    if m.tenu.is_some() { dist = dist.min(4.4); }
    match jeu.etat {
        Etat::Titre => { but = v(m.vue_charrette(1.0).translation) + Vec3::Y * 1.2; lacet = -0.55 + 0.10 * (s * 0.06).sin(); tangage = -0.03; dist = 7.5; }
        Etat::Fin => { but = v(m.au_sol(ter::D_PORTE + 12.0, 0.0)) + Vec3::Y * 6.0; lacet = 0.2 * (s * 0.05).sin(); tangage = 0.12; dist = 26.0; }
        _ => if m.tire { but.y += 0.2; }
    }
    if (vue.point - but).length() > 30.0 { vue.point = but; }
    let k = if jeu.etat == Etat::Jeu { 16.0 } else { 3.0 };
    vue.point = vue.point.lerp(but, 1.0 - (-temps.delta_secs() * k).exp());
    let rot = Quat::from_euler(EulerRot::YXZ, lacet, tangage, 0.0);
    let epaule = if jeu.etat == Etat::Jeu { rot * Vec3::X * 0.42 } else { Vec3::ZERO };
    let mut p = vue.point + epaule + rot * Vec3::Z * dist;
    // la caméra ne passe pas sous terre
    for i in 1..=6 {
        let d = dist * i as f32 / 6.0;
        let w = vue.point + epaule + rot * Vec3::Z * d;
        let h = m.sol(coeur::Vector::new(w.x, w.y, w.z)).0 + 0.35;
        if w.y < h { p.y = p.y.max(h + (p.y - w.y).max(0.0)); }
    }
    **cam = Transform::from_translation(p).looking_at(vue.point + epaule, Vec3::Y);
}

/// Couleurs du voyage, de l'aube à la nuit : [horizon, zénith, soleil], force du soleil, ambiance, densité de brume.
fn lumiere(h: f32) -> (Vec3, Vec3, Vec3, f32, f32, f32) {
    let k: [(f32, u32, u32, u32, f32, f32, f32); 6] = [
        (0.00, 0x5d6068, 0x2e3644, 0xd9a988, 3000.0, 420.0, 0.0135),
        (0.18, 0x7d8082, 0x4b5560, 0xe6d3b8, 4200.0, 430.0, 0.0105),
        (0.45, 0x7b7f80, 0x505a62, 0xdcdcd4, 3800.0, 400.0, 0.0100),
        (0.66, 0x7c6157, 0x3b3f4c, 0xe2925c, 3600.0, 300.0, 0.0095),
        (0.84, 0x2c303c, 0x141a26, 0x7d8fb4, 650.0, 150.0, 0.0110),
        (1.00, 0x181d28, 0x090d16, 0x8ba0cc, 700.0, 130.0, 0.0105),
    ];
    let i = k.windows(2).position(|w| h <= w[1].0).unwrap_or(4);
    let (a, b) = (k[i], k[i + 1]);
    let u = ((h - a.0) / (b.0 - a.0)).clamp(0.0, 1.0);
    let c = |x: u32, y: u32| teinte(x).lerp(teinte(y), u);
    let n = |x: f32, y: f32| x + (y - x) * u;
    (c(a.1, b.1), c(a.2, b.2), c(a.3, b.3), n(a.4, b.4), n(a.5, b.5), n(a.6, b.6))
}
fn lin(c: Vec3) -> Color { Color::linear_rgb(c.x, c.y, c.z) }
#[allow(clippy::too_many_arguments)]
fn ambiance(jeu: Res<Jeu>, pal: Res<Palette>, mut pays: ResMut<Paysage>, temps: Res<Time>, mut ma: ResMut<Assets<StandardMaterial>>, mut me: ResMut<Assets<Mesh>>, mut amb: ResMut<GlobalAmbientLight>,
    mut soleil: Single<(&mut DirectionalLight, &mut Transform), With<Soleil>>, cam: Single<(&Transform, &mut DistanceFog), (With<Camera3d>, Without<Soleil>)>,
    mut suit: Query<(&Suit, &mut Transform), (Without<Soleil>, Without<Camera3d>)>, mut tour: Single<&mut Transform, (With<TourLoin>, Without<Suit>, Without<Soleil>, Without<Camera3d>)>,
    mut lant: Single<&mut PointLight, With<Lanterne>>, mut fl: Query<(&Flocon, &mut Transform, &mut Visibility), (Without<Suit>, Without<Soleil>, Without<Camera3d>, Without<TourLoin>)>) {
    let m = &jeu.m;
    let h = m.heure();
    let (hor, zen, sol, force, amb0, brume) = lumiere(h);
    let d = m.distance();
    let col = (ter::lisse(1230.0, 1400.0, d) * (1.0 - ter::lisse(1640.0, 1760.0, d))) as f32;
    let (camera, mut fog) = cam.into_inner();
    let nuit = ((h - 0.74) / 0.12).clamp(0.0, 1.0);
    // le soleil tourne, puis la lune prend le relais
    let az = if nuit < 0.5 { -0.9 + 2.3 * h } else { 0.75 };
    let el = if nuit < 0.5 { 0.20 + 0.62 * (h * 4.2).sin().max(0.0) } else { 0.75 };
    let dir = Vec3::new(az.sin() * el.cos(), el.sin(), -az.cos() * el.cos());
    soleil.0.color = lin(sol);
    soleil.0.illuminance = force * (1.0 - 0.9 * (1.0 - ((h - 0.79).abs() / 0.05).clamp(0.0, 1.0)));
    *soleil.1 = Transform::from_translation(dir * 50.0).looking_at(Vec3::ZERO, Vec3::Y);
    amb.color = lin(hor.lerp(zen, 0.35) / hor.max_element().max(0.001));
    amb.brightness = amb0;
    let densite = brume * (1.0 + 0.35 * col);
    fog.color = lin(hor);
    fog.directional_light_color = lin(sol * 0.35 * (1.0 - 0.6 * nuit));
    fog.directional_light_exponent = 14.0;
    fog.falloff = FogFalloff::ExponentialSquared { density: densite };
    for (_, mut t) in &mut suit { t.translation = camera.translation - Vec3::Y * camera.translation.y * 0.9; }
    // la tour se devine de très loin, puis laisse la place à la vraie
    let (tx, tz) = ter::lieu(ter::D_PORTE + 34.0, 9.0);
    let vraie = v(m.local(tx, ter::sol(tx, tz).0, tz));
    let e = vraie - camera.translation;
    let l = Vec3::new(e.x, 0.0, e.z).length();
    let affiche = l.min(780.0);
    let grand = affiche / l * (1.0 + (l / 700.0).min(2.4));
    tour.translation = camera.translation + e * (affiche / l);
    tour.translation.y = camera.translation.y - 6.0 * (affiche / 780.0) + 20.0 * (l / 2000.0);
    if l < 260.0 { tour.translation = vraie; }
    tour.scale = Vec3::splat(if l < 260.0 { 1.0 } else { grand });
    if l < 120.0 { tour.scale = Vec3::splat(0.001); }
    let voile = [0.80f32, 0.62, 0.42 + 0.5 * (1.0 - ((l - 110.0) / 160.0).clamp(0.0, 1.0))];
    if (pays.heure - h).abs() > 0.002 || pays.heure == 0.0 || temps.elapsed_secs() < 2.0 || l < 400.0 {
        for (k, h_) in pal.loin.iter().enumerate() { if let Some(mut x) = ma.get_mut(h_) { x.base_color = lin((zen * 0.45).lerp(hor, voile[k])); } }
    }
    if (pays.heure - h).abs() > 0.002 || pays.heure == 0.0 {
        pays.heure = h.max(0.0001);
        if let Some(mut g) = me.get_mut(&pal.dome) {
            let pos: Vec<Vec3> = g.attribute(Mesh::ATTRIBUTE_POSITION).unwrap().as_float3().unwrap().iter().map(|p| Vec3::from(*p).normalize()).collect();
            let c: Vec<[f32; 4]> = pos.iter().map(|p| {
                let mut c = hor.lerp(zen, (p.y * 1.7 - 0.08).clamp(0.0, 1.0).powf(0.7));
                let s = p.dot(dir).max(0.0);
                c += sol * (0.30 * s.powi(9) + 0.10 * s.powi(3)) * (1.0 - 0.75 * nuit);
                [c.x, c.y, c.z, 1.0]
            }).collect();
            g.insert_attribute(Mesh::ATTRIBUTE_COLOR, c);
        }
    }
    let s = temps.elapsed_secs();
    lant.intensity = 95_000.0 * ((h - 0.55) / 0.2).clamp(0.0, 1.0) * (0.95 + 0.05 * (s * 8.0).sin());
    // neige au col, cendre au hameau
    let cendre = (1.0 - ((d - ter::D_HAMEAU).abs() / 70.0)).clamp(0.0, 1.0) as f32;
    let combien = (220.0 * col.max(cendre * 0.35)) as u32;
    for (f, mut t, mut vis) in &mut fl {
        if f.0 >= combien || jeu.etat == Etat::Titre { if *vis != Visibility::Hidden { *vis = Visibility::Hidden; } continue; }
        *vis = Visibility::Inherited;
        let r = |k: i64| ter::hasard(f.0 as i64, k, 7) as f32;
        let o = Vec3::new(m.origine.0 as f32, 0.0, m.origine.1 as f32) + camera.translation;
        let b = 24.0;
        let brut = Vec3::new(r(1) * b + s * (1.3 * col + 0.3) + (s * 0.8 + r(4) * 6.0).sin() * 0.5, r(2) * 12.0 - s * (0.8 + r(5) * 0.7), r(3) * b + (s * 0.6 + r(6) * 6.0).cos() * 0.5);
        let w = |a: f32, c: f32, l: f32| (a - c).rem_euclid(l) - l / 2.0;
        t.translation = camera.translation + Vec3::new(w(brut.x, o.x, b), w(brut.y, o.y, 12.0), w(brut.z, o.z, b));
    }
    let _ = &pal.lueur;
}
fn bruits(mut c: Commands, mut jeu: ResMut<Jeu>, sons: Res<son::Sons>, temps: Res<Time>, mut bo: Query<(&son::Boucle, &mut AudioSink)>, mut pas: Local<(f32, f32, bool, f32)>) {
    let joue = matches!(jeu.etat, Etat::Jeu | Etat::Fin);
    let pause = if jeu.etat == Etat::Pause { 0.3 } else { 1.0 };
    let m = &mut jeu.m;
    let mut vus = 0;
    for b in std::mem::take(&mut m.bruits) {
        vus += 1; if vus > 5 { break; }
        let r = 0.9 + 0.2 * (temps.elapsed_secs() * 91.7).fract();
        match b {
            Bruit::Choc(f) => son::joue(&mut c, &sons.choc, 0.15 + 0.55 * f, r),
            Bruit::Cloche(f) => if temps.elapsed_secs() - pas.3 > 1.1 { pas.3 = temps.elapsed_secs(); son::joue(&mut c, &sons.cloche, 0.05 + 0.25 * f, r) },
            Bruit::Corde => son::joue(&mut c, &sons.corde, 0.7, 1.0),
            Bruit::Noue => son::joue(&mut c, &sons.corde, 0.18, 0.7),
            Bruit::Bascule => son::joue(&mut c, &sons.choc, 0.9, 0.6),
            Bruit::Pose => son::joue(&mut c, &sons.choc, 0.12, 0.8),
        }
    }
    let k = if m.joueur.vitesse > 2.4 { 1.0 } else { 0.73 };
    for (w, der, f) in [(&m.joueur, 0, 0.20), (&m.maur, 1, 0.09)] {
        let av = if der == 0 { &mut pas.0 } else { &mut pas.1 };
        if joue && w.phase - *av > k { *av = w.phase; if der == 0 || m.compagnon() { son::joue(&mut c, &sons.pas[(w.phase * 3.7) as usize % 4], f, 0.9 + 0.2 * (w.phase * 7.3).fract()); } }
        if w.phase < *av { *av = w.phase; }
    }
    // la cloche de la fin, au moment où le texte la raconte
    let sonne = m.recit.ligne.as_ref().is_some_and(|l| l.1.contains("une note tombe") || l.1.contains("cloche sonne"));
    if sonne && !pas.2 { let pres = m.recit.scene() == Some("fin_a"); son::joue(&mut c, &sons.grande_cloche, if pres { 0.8 } else { 0.22 }, 1.0); }
    pas.2 = sonne;
    let d = m.distance();
    let haut = (ter::lisse(1150.0, 1380.0, d) * (1.0 - ter::lisse(1600.0, 1780.0, d))) as f32;
    let feu = v(m.au_sol(ter::D_CAMP, -5.0)).distance(v(m.joueur.pos));
    let dt = 1.0 - (-temps.delta_secs() * 3.0).exp();
    for (b, mut s) in &mut bo {
        let but = match b {
            son::Boucle::Vent => 0.16 + 0.34 * haut,
            son::Boucle::Roues => if joue && m.tire { 0.34 * (m.joueur.vitesse / 1.2).clamp(0.0, 1.0) } else { 0.0 },
            son::Boucle::Feu => 0.55 * (1.0 - feu / 22.0).clamp(0.0, 1.0),
            son::Boucle::Eau => 0.4 * (1.0 - ((d - ter::D_GUE).abs() as f32 / 55.0)).clamp(0.0, 1.0),
        };
        let v = s.volume().to_linear();
        s.set_volume(Volume::Linear(v + (but * pause - v) * dt));
    }
}

/// Outil de développement : LR_ESSAI=1 place le jeu à plusieurs endroits et prend des captures.
mod essai {
    use super::*;
    use bevy::render::view::screenshot::{save_to_disk, Screenshot};
    pub fn photos(mut c: Commands, mut jeu: ResMut<Jeu>, mut vue: ResMut<Vue>, mut n: Local<(usize, u32)>, mut fin: MessageWriter<AppExit>) {
        // nom, distance, lacet relatif, tangage, zoom, compagnon, camp, secondes simulées
        let plans: &[(&str, f64, f32, f32, f32, bool, bool, f32)] = &[
            ("titre", 4.0, 0.0, 0.0, 6.0, false, false, 0.0), ("depart", 4.0, 0.0, -0.2, 6.4, false, false, 4.0), ("route", 120.0, 0.12, -0.12, 6.4, false, false, 9.0), ("boue", 405.0, -0.6, -0.2, 6.0, false, false, 5.0),
            ("rencontre", 634.0, 0.5, -0.15, 6.0, false, false, 9.0), ("choix", 634.0, 0.5, -0.15, 6.0, false, false, 17.0), ("gue", 885.0, -0.7, -0.25, 7.0, true, false, 7.0), ("hameau", 1160.0, 0.35, -0.08, 7.0, true, false, 6.0),
            ("col", 1360.0, -0.75, -0.22, 8.5, true, false, 6.0), ("feu", 1524.0, 1.0, -0.12, 6.0, true, true, 26.0), ("nuit", 1690.0, 0.3, -0.1, 6.5, true, true, 5.0), ("porte", 1925.0, 0.12, -0.04, 7.0, true, true, 5.0), ("fin", 1955.0, 0.1, 0.0, 7.0, true, true, 60.0),
        ];
        let seul = std::env::var("LR_ESSAI").unwrap_or_default();
        while n.0 < plans.len() && seul != "1" && !seul.split(',').any(|s| s == plans[n.0].0) { n.0 += 1; }
        if n.0 >= plans.len() { n.1 += 1; if n.1 > 40 { fin.write(AppExit::Success); } return; }
        let p = plans[n.0];
        if n.1 == 0 && p.0 != "titre" {
            let mut m = Monde::nouveau(HISTOIRE).unwrap();
            for s in ["depart", "brancards", "tour", "croix", "boue", "epave", "silence1"] { m.recit.jouees.push(s.into()); }
            if p.1 > 700.0 { for s in ["rencontre", "chargee", "route1", "montee1", "gue", "apres_gue"] { m.recit.jouees.push(s.into()); } }
            if p.1 > 1200.0 { for s in ["hameau"] { m.recit.jouees.push(s.into()); } }
            if p.1 > 1400.0 { for s in ["confidence", "approche_camp"] { m.recit.jouees.push(s.into()); } }
            if p.1 > 1600.0 { for s in ["veillee"] { m.recit.jouees.push(s.into()); } m.recit.pose("verite", 1); }
            if p.1 > 1800.0 { for s in ["nuit1", "portes"] { m.recit.jouees.push(s.into()); } }
            if p.5 { for k in ["aide", "compagnon", "en_route"] { m.recit.pose(k, 1); } }
            let s = if p.1 > 10.0 { m.range(&[0, 1, 2, 3, 4, 5], true); if p.5 { m.range(&[CAISSE], false); } Some(m.sauver()) } else { None };
            if let Some(s) = s {
                let s: String = s.lines().map(|l| if l.starts_with("d ") { format!("d {}\n", p.1) } else if l.starts_with("camp") { format!("camp {}\n", (p.6 && p.1 > 1600.0) as i32) } else { format!("{l}\n") }).collect();
                m = Monde::nouveau(HISTOIRE).unwrap(); m.charger(&s).unwrap();
            }
            for k in 0..(p.7 * 60.0) as i32 {
                let mut e = Entrees { lacet: m.joueur.lacet, tangage: -0.2, ..default() };
                if p.0 == "feu" { let w = m.au_sol(ter::D_CAMP, -5.0) - m.joueur.pos; e.lacet = (-w.x).atan2(-w.z); if !m.assis { e.avant = 1.0; if m.cible() == Cible::Feu { e.action = true; } } }
                else if p.1 > 10.0 && !m.arrive { if !m.tire { let w = m.char_pose.transform_point(coeur::Vector::new(0.0, 0.0, -2.1)) - m.joueur.pos; e.lacet = (-w.x).atan2(-w.z); if m.cible() == Cible::Brancards { e.action = true; } else if k > 30 { e.avant = 1.0; } } else if !m.auto { e.auto = true; } }
                m.pas(&e);
            }
            m.bruits.clear();
            vue.lacet = m.joueur.lacet + p.2; vue.tangage = p.3; vue.zoom = p.4; vue.repos = 0.0;
            println!("{} : d {:.0} renversée {} chargés {}", p.0, m.distance(), m.est_renversee(), m.objets.iter().filter(|o| o.charge).count());
            jeu.etat = if m.fini { Etat::Fin } else { Etat::Jeu };
            jeu.m = m;
        }
        n.1 += 1;
        vue.repos = 0.0;
        if n.1 == if p.0 == "titre" { 60 } else { 14 } { c.spawn(Screenshot::primary_window()).observe(save_to_disk(format!("/tmp/plans/{}.png", p.0))); }
        if n.1 == if p.0 == "titre" { 64 } else { 18 } { n.0 += 1; n.1 = 0; }
    }
    /// Joue une petite partie avec de faux doigts, à deux mains, pour vérifier les commandes tactiles.
    pub fn doigts(mut n: Local<u32>, mut e: MessageWriter<bevy::input::touch::TouchInput>, w: Single<(Entity, &Window)>, jeu: Res<Jeu>, mut c: Commands, mut fin: MessageWriter<AppExit>, vue: Res<Vue>) {
        use bevy::input::touch::{TouchInput, TouchPhase as P};
        *n += 1;
        let (id, f) = *w;
        let t = Vec2::new(f.width(), f.height());
        let h = t.y;
        let mut d = |doigt: u64, phase: P, p: Vec2| { e.write(TouchInput { phase, position: p, window: id, force: None, id: doigt }); };
        let (gauche, droite) = (Vec2::new(0.4 * h, 0.7 * h), Vec2::new(t.x * 0.6, 0.35 * h));
        let action = Vec2::new(t.x - 0.20 * h, h - 0.23 * h);
        match *n {
            30 => d(1, P::Started, Vec2::new(t.x / 2.0, 0.62 * h)), 32 => d(1, P::Ended, Vec2::new(t.x / 2.0, 0.62 * h)),
            40 => { println!("doigts : après Partir, {:?}, d {:.1}, lacet {:.2}", jeu.etat, jeu.m.distance(), vue.lacet); d(2, P::Started, gauche); d(3, P::Started, droite); }
            41..=70 => { d(2, P::Moved, gauche + Vec2::new(0.0, -0.2 * h)); d(3, P::Moved, droite + Vec2::new(-(*n as f32 - 40.0) * 0.004 * h, 0.0)); }
            71 => { println!("doigts : marche et regard, d {:.1}, lacet {:.2}", jeu.m.distance(), vue.lacet); c.spawn(Screenshot::primary_window()).observe(save_to_disk("/tmp/plans/doigts_marche.png")); }
            75 => { d(3, P::Ended, droite); }
            76..=400 if jeu.m.geste().is_none() => { d(2, P::Moved, gauche + Vec2::new(0.0, -0.2 * h)); }
            76..=400 => { println!("doigts : bouton {:?} à l'image {}", jeu.m.geste(), *n); d(2, P::Ended, gauche); *n = 400; }
            406 => d(4, P::Started, action), 408 => d(4, P::Ended, action),
            420 => { println!("doigts : tenu {:?}, bouton {:?}", jeu.m.tenu, jeu.m.geste()); c.spawn(Screenshot::primary_window()).observe(save_to_disk("/tmp/plans/doigts_prend.png")); }
            424 => d(5, P::Started, Vec2::new(t.x - 0.10 * h, 0.09 * h)), 426 => d(5, P::Ended, Vec2::ZERO),
            432 => { println!("doigts : {:?}", jeu.etat); c.spawn(Screenshot::primary_window()).observe(save_to_disk("/tmp/plans/doigts_pause.png")); }
            445 => { fin.write(AppExit::Success); }
            _ => {}
        }
    }
}
