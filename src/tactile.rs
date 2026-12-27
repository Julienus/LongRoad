//! Commandes au doigt : pouce gauche pour marcher, pouce droit pour regarder, boutons selon la situation.
use crate::{Etat, Jeu};
use bevy::prelude::*;
use coeur::monde::Monde;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Touche { Action, Corde, Tourner, Auto, Forcer, Pause, Choix(usize), Partir, Reprendre }
const TOUTES: [Touche; 11] = [Touche::Action, Touche::Corde, Touche::Tourner, Touche::Auto, Touche::Forcer, Touche::Pause, Touche::Choix(0), Touche::Choix(1), Touche::Choix(2), Touche::Partir, Touche::Reprendre];

#[derive(Resource, Default)]
pub struct Tactile {
    /// vrai dès qu'un doigt a touché l'écran (toujours vrai sur téléphone)
    pub actif: bool,
    manche: Option<(u64, Vec2)>,
    vue: Option<u64>,
    tenus: Vec<(u64, Touche)>,
    pub marche: Vec2,
    pub regard: Vec2,
    pub appuis: Vec<Touche>,
    doigt: Vec2,
}
impl Tactile {
    pub fn nouveau(actif: bool) -> Self { Tactile { actif, ..default() } }
    pub fn tenu(&self, t: Touche) -> bool { self.tenus.iter().any(|x| x.1 == t) }
    pub fn appui(&self, t: Touche) -> bool { self.appuis.contains(&t) }
}
/// Texte d'un bouton, ou rien s'il n'a pas lieu d'être affiché.
fn libelle(t: Touche, etat: Etat, sauvegarde: bool, m: &Monde) -> Option<String> {
    let jeu = etat == Etat::Jeu && !m.fini;
    match t {
        Touche::Partir => match etat { Etat::Titre => Some("Partir".into()), Etat::Pause => Some("Reprendre".into()), Etat::Fin => Some("Revenir au début".into()), _ => None },
        Touche::Reprendre => (etat == Etat::Titre && sauvegarde).then(|| "Reprendre le voyage".into()),
        _ if !jeu => None,
        Touche::Pause => Some("II".into()),
        Touche::Choix(i) => m.recit.choix.get(i).map(|c| c.0.clone()),
        Touche::Action => m.geste().map(String::from),
        Touche::Corde => m.geste_corde().map(String::from),
        Touche::Tourner => m.tenu.map(|_| "Tourner".into()),
        Touche::Auto => (m.tire || (m.tenu.is_none() && !m.assis)).then(|| if m.auto { "Arrêter".into() } else { "Marcher seul".into() }),
        Touche::Forcer => (!m.assis && m.tenu.is_none()).then(|| if m.tire { "Forcer".into() } else { "Courir".into() }),
    }
}
/// Place d'un bouton à l'écran : (centre, taille, rond). Unité : hauteur d'écran.
fn place(t: Touche, e: Vec2, etat: Etat) -> (Vec2, Vec2, bool) {
    let h = e.y;
    let rond = |dx: f32, dy: f32, r: f32| (Vec2::new(e.x - dx * h, h - dy * h), Vec2::splat(2.0 * r * h), true);
    let large = |y: f32, w: f32| (Vec2::new(e.x / 2.0, y * h), Vec2::new((w * h).min(e.x * 0.62), 0.105 * h), false);
    match t {
        Touche::Action => rond(0.20, 0.23, 0.115),
        Touche::Forcer => rond(0.44, 0.17, 0.088),
        Touche::Corde | Touche::Auto => rond(0.37, 0.41, 0.088),
        Touche::Tourner => rond(0.17, 0.51, 0.088),
        Touche::Pause => (Vec2::new(e.x - 0.10 * h, 0.09 * h), Vec2::splat(0.11 * h), true),
        Touche::Choix(i) => large(0.60 + 0.125 * i as f32, 1.05),
        Touche::Partir => large(if etat == Etat::Fin { 0.90 } else { 0.66 }, 0.62),
        Touche::Reprendre => large(0.79, 0.62),
    }
}
/// La corde remplace la marche automatique au même endroit ; deux boutons ne se superposent jamais.
fn visibles(etat: Etat, sauvegarde: bool, m: &Monde) -> Vec<(Touche, String)> {
    let mut v: Vec<(Touche, String)> = TOUTES.iter().filter_map(|t| libelle(*t, etat, sauvegarde, m).map(|s| (*t, s))).collect();
    if v.iter().any(|x| x.0 == Touche::Corde) { v.retain(|x| x.0 != Touche::Auto); }
    if v.iter().any(|x| matches!(x.0, Touche::Choix(_))) { v.retain(|x| !matches!(x.0, Touche::Auto | Touche::Forcer | Touche::Corde)); }
    v
}
pub fn lis(mut t: ResMut<Tactile>, touches: Res<Touches>, jeu: Res<Jeu>, fenetre: Single<&Window>) {
    let t = &mut *t;
    t.appuis.clear(); t.regard = Vec2::ZERO; t.marche = Vec2::ZERO;
    if touches.any_just_pressed() { t.actif = true; }
    if !t.actif { return; }
    let e = Vec2::new(fenetre.width(), fenetre.height());
    let boutons = visibles(jeu.etat, jeu.sauvegarde, &jeu.m);
    for d in touches.iter_just_pressed() {
        let p = d.position();
        let touche = boutons.iter().find(|(b, _)| { let (c, s, rond) = place(*b, e, jeu.etat); if rond { p.distance(c) < s.x * 0.56 } else { ((p - c).abs().cmple(s * 0.54)).all() } });
        if let Some((b, _)) = touche { t.appuis.push(*b); t.tenus.push((d.id(), *b)); }
        else if p.x < e.x * 0.42 { if t.manche.is_none() { t.manche = Some((d.id(), p)); } }
        else if t.vue.is_none() { t.vue = Some(d.id()); }
    }
    t.tenus.retain(|(id, _)| touches.get_pressed(*id).is_some());
    if let Some((id, o)) = t.manche {
        match touches.get_pressed(id) {
            Some(d) => { let v = (d.position() - o) / (0.13 * e.y); t.marche = v.clamp_length_max(1.0); t.doigt = o + (d.position() - o).clamp_length_max(0.13 * e.y); }
            None => t.manche = None,
        }
    }
    if let Some(id) = t.vue { match touches.get_pressed(id) { Some(d) => t.regard = d.delta() / e.y * 2.4, None => t.vue = None } }
}

#[derive(Component)] pub struct Bouton(usize);
#[derive(Component)] pub struct Manche(bool);
pub fn installe(mut c: Commands, mut f: ResMut<Assets<Font>>) {
    let police = f.add(Font::from_bytes(include_bytes!("../assets/polices/EBGaramond12-Regular.ttf").to_vec()));
    for i in 0..TOUTES.len() {
        c.spawn((Bouton(i), Node { position_type: PositionType::Absolute, display: Display::None, align_items: AlignItems::Center, justify_content: JustifyContent::Center, border: UiRect::all(Val::Px(1.5)), padding: UiRect::horizontal(Val::Vh(1.0)), ..default() },
            BackgroundColor(Color::NONE), BorderColor::all(Color::srgba(0.90, 0.87, 0.80, 0.45)), GlobalZIndex(5)))
            .with_child((Text::default(), TextFont { font: police.clone().into(), font_size: FontSize::Vh(3.7), ..default() }, TextColor(Color::srgb(0.92, 0.89, 0.82)), TextLayout::new(Justify::Center, LineBreak::WordBoundary)));
    }
    for petit in [false, true] {
        c.spawn((Manche(petit), Node { position_type: PositionType::Absolute, display: Display::None, border: UiRect::all(Val::Px(1.5)), ..default() }, BackgroundColor(Color::srgba(0.9, 0.87, 0.8, if petit { 0.35 } else { 0.06 })), BorderColor::all(Color::srgba(0.90, 0.87, 0.80, 0.35)), GlobalZIndex(4)));
    }
}
pub fn affiche(t: Res<Tactile>, jeu: Res<Jeu>, fenetre: Single<&Window>, mut b: Query<(&Bouton, &mut Node, &mut BackgroundColor, &Children), Without<Manche>>, mut textes: Query<&mut Text>, mut ma: Query<(&Manche, &mut Node), Without<Bouton>>) {
    let e = Vec2::new(fenetre.width(), fenetre.height());
    let v = if t.actif { visibles(jeu.etat, jeu.sauvegarde, &jeu.m) } else { vec![] };
    let cadre = |n: &mut Node, c: Vec2, s: Vec2, r: f32| { n.display = Display::Flex; n.left = Val::Px(c.x - s.x / 2.0); n.top = Val::Px(c.y - s.y / 2.0); n.width = Val::Px(s.x); n.height = Val::Px(s.y); n.border_radius = BorderRadius::all(Val::Px(r)); };
    for (i, mut n, mut fond, enfants) in &mut b {
        let touche = TOUTES[i.0];
        let Some((_, s)) = v.iter().find(|x| x.0 == touche) else { if n.display != Display::None { n.display = Display::None; } continue; };
        let (c, taille, rond) = place(touche, e, jeu.etat);
        cadre(&mut n, c, taille, if rond { taille.x / 2.0 } else { 6.0 });
        let on = t.tenu(touche) || (touche == Touche::Auto && jeu.m.auto);
        fond.0 = if on { Color::srgba(0.55, 0.36, 0.20, 0.75) } else { Color::srgba(0.04, 0.04, 0.05, 0.50) };
        if let Some(mut x) = enfants.first().and_then(|e| textes.get_mut(*e).ok()) { if x.0 != *s { x.0 = s.clone(); } }
    }
    for (m, mut n) in &mut ma {
        match t.manche { Some((_, o)) if jeu.etat == Etat::Jeu => if m.0 { cadre(&mut n, t.doigt, Vec2::splat(0.11 * e.y), 0.055 * e.y) } else { cadre(&mut n, o, Vec2::splat(0.27 * e.y), 0.135 * e.y) }, _ => n.display = Display::None }
    }
}
