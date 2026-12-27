//! Textes à l'écran : objectif, dialogues, choix, titre, pause, fin.
use crate::{Etat, Jeu};
use crate::tactile::Tactile;
use bevy::prelude::*;

#[derive(Component, PartialEq, Clone, Copy)]
pub enum Zone { Objectif, Qui, Dit, Choix, Invite, Message, Titre, SousTitre, Menu, Voile, Souffle, Temps, Bandeau }

const CLAIR: Color = Color::srgb(0.90, 0.87, 0.80);
const DOUX: Color = Color::srgba(0.86, 0.83, 0.76, 0.78);
const BRAISE: Color = Color::srgb(0.90, 0.62, 0.36);

pub fn installe(mut c: Commands, mut f: ResMut<Assets<Font>>) {
    let droit = f.add(Font::from_bytes(include_bytes!("../assets/polices/EBGaramond12-Regular.ttf").to_vec()));
    let capitales = f.add(Font::from_bytes(include_bytes!("../assets/polices/EBGaramondSC12-Regular.ttf").to_vec()));
    let police = |h: &Handle<Font>, t: f32| TextFont { font: h.clone().into(), font_size: FontSize::Vh(t), ..default() };
    let ombre = || TextShadow { offset: Vec2::splat(1.5), color: Color::srgba(0.0, 0.0, 0.0, 0.8) };
    c.spawn((Zone::Voile, Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() }, BackgroundColor(Color::srgba(0.02, 0.02, 0.03, 0.0)), GlobalZIndex(1)));
    c.spawn((Zone::Objectif, Text::default(), police(&droit, 2.5), TextColor(DOUX), ombre(), Node { position_type: PositionType::Absolute, left: Val::Vw(2.6), top: Val::Vh(3.6), max_width: Val::Vw(34.0), ..default() }));
    c.spawn((Zone::Message, Text::default(), police(&droit, 2.9), TextColor(BRAISE), TextLayout::new(Justify::Center, LineBreak::WordBoundary), ombre(),
        Node { position_type: PositionType::Absolute, top: Val::Vh(13.0), left: Val::Vw(20.0), width: Val::Vw(60.0), justify_content: JustifyContent::Center, ..default() }));
    c.spawn((Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), bottom: Val::Vh(9.5), flex_direction: FlexDirection::Column, align_items: AlignItems::Center, ..default() }, GlobalZIndex(2))).with_children(|p| {
        p.spawn((Zone::Bandeau, Node { flex_direction: FlexDirection::Column, align_items: AlignItems::Center, max_width: Val::Vw(58.0), padding: UiRect::axes(Val::Vh(3.0), Val::Vh(1.5)), ..default() }, BackgroundColor(Color::srgba(0.03, 0.03, 0.04, 0.0)))).with_children(|p| {
            p.spawn((Zone::Qui, Text::default(), police(&capitales, 2.5), TextColor(BRAISE), ombre()));
            p.spawn((Zone::Dit, Text::default(), police(&droit, 3.5), TextColor(CLAIR), TextLayout::new(Justify::Center, LineBreak::WordBoundary), ombre()));
            p.spawn((Zone::Choix, Text::default(), police(&droit, 3.3), TextColor(CLAIR), ombre()));
            p.spawn((Zone::Temps, Node { height: Val::Px(2.0), width: Val::Px(0.0), margin: UiRect::top(Val::Vh(1.0)), ..default() }, BackgroundColor(BRAISE.with_alpha(0.7))));
        });
    });
    c.spawn((Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), bottom: Val::Vh(3.2), justify_content: JustifyContent::Center, ..default() }, GlobalZIndex(2))).with_child((Zone::Invite, Text::default(), police(&droit, 2.4), TextColor(DOUX), TextLayout::new(Justify::Center, LineBreak::WordBoundary), ombre()));
    c.spawn((Zone::Souffle, Node { position_type: PositionType::Absolute, left: Val::Vw(2.6), bottom: Val::Vh(4.0), height: Val::Px(3.0), width: Val::Px(0.0), ..default() }, BackgroundColor(CLAIR.with_alpha(0.55))));
    c.spawn((Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(100.0), flex_direction: FlexDirection::Column, align_items: AlignItems::Center, justify_content: JustifyContent::Center, row_gap: Val::Vh(1.6), ..default() }, GlobalZIndex(3))).with_children(|p| {
        p.spawn((Zone::Titre, Text::default(), police(&capitales, 11.0), TextColor(CLAIR), ombre()));
        p.spawn((Zone::SousTitre, Text::default(), police(&droit, 3.2), TextColor(CLAIR), TextLayout::new(Justify::Center, LineBreak::WordBoundary), ombre()));
        p.spawn((Zone::Menu, Text::default(), police(&droit, 2.6), TextColor(DOUX), TextLayout::new(Justify::Center, LineBreak::WordBoundary), ombre(), Node { margin: UiRect::top(Val::Vh(4.0)), ..default() }));
    });
}
pub const TOUCHES: &str = "Z Q S D  marcher     Souris  regarder     Molette  reculer la vue\nE  prendre, poser, tirer     F  arrimer     R  tourner l'objet\nEspace  marche automatique     Maj  courir ou forcer     1 2 3  répondre";

const DOIGTS: &str = "Pouce gauche  marcher     Pouce droit  regarder\nLes boutons changent selon ce qui est à portée";
/// Au doigt, l'écran est petit : les textes du jeu grossissent.
fn grossit(z: &Zone) -> Option<f32> { Some(match z { Zone::Objectif => 3.4, Zone::Qui => 3.2, Zone::Dit => 4.7, Zone::Message => 3.9, Zone::Invite => 3.2, Zone::SousTitre => 4.0, Zone::Menu => 3.4, _ => return None }) }

pub fn affiche(jeu: Res<Jeu>, doigts: Res<Tactile>, mut grand: Local<bool>, mut polices: Query<(&Zone, &mut TextFont)>, mut z: Query<(&Zone, Option<&mut Text>, Option<&mut Node>, Option<&mut BackgroundColor>)>) {
    let tac = doigts.actif;
    if tac && !*grand { *grand = true; for (z, mut f) in &mut polices { if let Some(t) = grossit(z) { f.font_size = FontSize::Vh(t); } } }
    let m = &jeu.m;
    let enjeu = jeu.etat == Etat::Jeu;
    let ligne = m.recit.ligne.as_ref().filter(|_| enjeu);
    let choix = enjeu && !m.recit.choix.is_empty();
    for (zone, texte, noeud, fond) in &mut z {
        let s: Option<String> = match zone {
            Zone::Objectif => Some(if enjeu { m.objectif() } else { String::new() }),
            Zone::Message => Some(match &m.message { Some((s, _)) if enjeu => s.clone(), _ => String::new() }),
            Zone::Qui => Some(match ligne { Some((q, _)) if q == "MAUR" => if m.compagnon() { "Maur".into() } else { "L'homme".into() }, Some((q, _)) if q == "MOI" => "Toi".into(), Some((q, _)) if q != "*" => q.clone(), _ => String::new() }),
            Zone::Dit => Some(ligne.map(|l| l.1.clone()).unwrap_or_default()),
            Zone::Choix => Some(if choix && !tac { m.recit.choix.iter().enumerate().map(|(i, c)| format!("{}   {}", i + 1, c.0)).collect::<Vec<_>>().join("\n") } else { String::new() }),
            Zone::Invite => Some(if tac && jeu.etat == Etat::Titre { format!("{DOIGTS}{}", jeu.avertit.as_ref().map(|a| format!("\n{a}")).unwrap_or_default()) }
                else if tac && jeu.etat == Etat::Pause { format!("{DOIGTS}\nLe voyage s'enregistre à la rencontre et au feu de camp.") }
                else if enjeu && !choix { if tac { m.invite_court().unwrap_or_default() } else { m.invite().unwrap_or_default() } } else { String::new() }),
            Zone::Titre => Some(match jeu.etat { Etat::Titre => "La Longue Route", Etat::Pause => "Pause", Etat::Fin => "Haute-Garde", _ => "" }.into()),
            Zone::SousTitre => Some(match jeu.etat {
                Etat::Titre => "Premier voyage : de Brumeval à Haute-Garde".into(),
                Etat::Fin => {
                    let (s, max, n) = m.paie();
                    let min = (m.temps / 60.0).round() as i32;
                    let mut t = format!("{n} marchandises livrées sur 6\n{s} sous, sur {max} promis\n{min} minutes de route");
                    if s * 10 >= max * 9 { t += "\n\nOn te redonnera du travail."; } else if s * 2 < max { t += "\n\nOn te paie sans te regarder."; }
                    t
                }
                _ => String::new(),
            }),
            Zone::Menu => Some(match jeu.etat {
                Etat::Titre | Etat::Pause | Etat::Fin if tac => String::new(),
                Etat::Titre => format!("Entrée  partir{}     Échap  quitter\n\n{TOUCHES}{}", if jeu.sauvegarde { "     C  reprendre le voyage" } else { "" }, jeu.avertit.as_ref().map(|a| format!("\n\n{a}")).unwrap_or_default()),
                Etat::Pause => format!("{TOUCHES}\n\nÉchap  reprendre     F10  quitter\nLe voyage s'enregistre à la rencontre et au feu de camp."),
                Etat::Fin => "Entrée  revenir au début".into(),
                _ => String::new(),
            }),
            _ => None,
        };
        if let (Some(s), Some(mut t)) = (s, texte) { if t.0 != s { t.0 = s; } }
        match zone {
            Zone::Voile => if let Some(mut f) = fond { let a = match jeu.etat { Etat::Titre => 0.30, Etat::Pause => 0.55, Etat::Fin => 0.42, _ => if m.fini { 0.3 } else { 0.0 } }; f.0 = Color::srgba(0.02, 0.02, 0.03, a); },
            Zone::Bandeau => if let Some(mut f) = fond {
                if let Some(mut n) = noeud { let l = Val::Vw(if tac { 45.0 } else { 58.0 }); if n.max_width != l { n.max_width = l; } }
                f.0 = Color::srgba(0.03, 0.03, 0.04, if ligne.is_some() || (choix && !tac) { 0.42 } else { 0.0 }); },
            Zone::Temps => if let Some(mut n) = noeud { n.width = Val::Vw(if choix { 22.0 * m.recit.temps_choix() } else { 0.0 }); },
            Zone::Souffle => if let Some(mut n) = noeud { n.width = Val::Vw(if enjeu && m.souffle < 0.98 { 14.0 * m.souffle } else { 0.0 }); },
            _ => {}
        }
    }
}
