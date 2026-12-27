//! Tous les sons sont synthétisés au lancement : aucun fichier audio.
use bevy::audio::{AudioSource, Volume};
use bevy::prelude::*;
use coeur::terrain::hasard;

#[derive(Resource)]
pub struct Sons { pub pas: Vec<Handle<AudioSource>>, pub choc: Handle<AudioSource>, pub cloche: Handle<AudioSource>, pub corde: Handle<AudioSource>, pub grande_cloche: Handle<AudioSource> }
#[derive(Component, PartialEq, Clone, Copy)]
pub enum Boucle { Vent, Roues, Feu, Eau }

const HZ: usize = 22050;
pub fn wav(s: &[f32]) -> AudioSource {
    let mut b = Vec::with_capacity(44 + s.len() * 2);
    let n = (s.len() * 2) as u32;
    b.extend(b"RIFF"); b.extend((36 + n).to_le_bytes()); b.extend(b"WAVEfmt "); b.extend(16u32.to_le_bytes());
    b.extend(1u16.to_le_bytes()); b.extend(1u16.to_le_bytes()); b.extend((HZ as u32).to_le_bytes()); b.extend((HZ as u32 * 2).to_le_bytes());
    b.extend(2u16.to_le_bytes()); b.extend(16u16.to_le_bytes()); b.extend(b"data"); b.extend(n.to_le_bytes());
    for x in s { b.extend(((x.clamp(-1.0, 1.0) * 32000.0) as i16).to_le_bytes()); }
    AudioSource { bytes: b.into() }
}
fn souffle(n: usize, k: u64) -> Vec<f32> { (0..n).map(|i| hasard(i as i64, 0, k) as f32 * 2.0 - 1.0).collect() }
fn doux(v: &mut [f32], f: f32) { let a = 1.0 - (-std::f32::consts::TAU * f / HZ as f32).exp(); let mut y = 0.0; for x in v { y += a * (*x - y); *x = y; } }
fn norme(mut v: Vec<f32>, g: f32) -> Vec<f32> { let m = v.iter().fold(0.001f32, |a, x| a.max(x.abs())); for x in &mut v { *x *= g / m; } v }
/// Raccorde la fin au début pour boucler sans clic.
fn boucle(v: Vec<f32>, r: usize) -> Vec<f32> { let n = v.len() - r; (0..n).map(|i| if i < r { let u = i as f32 / r as f32; v[i] * u.sqrt() + v[n + i] * (1.0 - u).sqrt() } else { v[i] }).collect() }
fn frappe(d: f32, f: f32, k: u64, corps: f32) -> Vec<f32> {
    let n = (d * HZ as f32) as usize;
    let mut v = souffle(n, k); doux(&mut v, f); doux(&mut v, f);
    let v = norme(v, 1.0);
    (0..n).map(|i| { let t = i as f32 / HZ as f32; (v[i] * 0.7 + corps * (std::f32::consts::TAU * f * 0.35 * t).sin()) * (-t * 5.0 / d).exp() * (t * 300.0).min(1.0) }).collect()
}
fn cloche(d: f32, f: f32, etouffe: f32) -> Vec<f32> {
    let n = (d * HZ as f32) as usize;
    let part = [(0.5, 0.5, 0.7), (1.0, 0.8, 1.0), (1.19, 0.5, 1.5), (1.5, 0.35, 1.9), (2.0, 0.55, 2.4), (2.74, 0.25, 4.0), (4.07, 0.12, 7.0)];
    norme((0..n).map(|i| { let t = i as f32 / HZ as f32; let fin = ((d - t) / 0.3).clamp(0.0, 1.0); part.iter().map(|(r, a, k)| a * (std::f32::consts::TAU * f * r * t).sin() * (-t * k * etouffe).exp()).sum::<f32>() * (t * 400.0).min(1.0) * fin }).collect(), 0.8)
}
pub fn installe(mut c: Commands, mut a: ResMut<Assets<AudioSource>>) {
    let mut pas = vec![];
    for k in 0..4 { pas.push(a.add(wav(&norme(frappe(0.16, 420.0 + 90.0 * k as f32, 50 + k, 0.3), 0.5)))); }
    let mut corde = frappe(0.35, 2600.0, 71, 0.2); let c2 = frappe(0.35, 300.0, 72, 0.9); for (x, y) in corde.iter_mut().zip(c2) { *x = *x * 0.6 + y * 0.5; }
    c.insert_resource(Sons {
        pas, choc: a.add(wav(&norme(frappe(0.32, 330.0, 60, 0.9), 0.8))), corde: a.add(wav(&norme(corde, 0.8))),
        cloche: a.add(wav(&cloche(1.6, 523.0, 1.8))), grande_cloche: a.add(wav(&cloche(7.0, 523.0, 0.42))),
    });
    // vent : souffle filtré dont la force ondule
    let n = HZ * 14;
    let mut v = souffle(n, 80); doux(&mut v, 420.0); doux(&mut v, 700.0);
    let mut o = souffle(n, 81); doux(&mut o, 0.35); doux(&mut o, 0.5); let o = norme(o, 1.0);
    let v = norme(v, 1.0).iter().zip(&o).map(|(x, y)| x * (0.55 + 0.45 * y)).collect();
    let vent = boucle(v, HZ * 2);
    // roues : grondement et grincement régulier
    let n = HZ * 5;
    let mut g = souffle(n, 82); doux(&mut g, 160.0); doux(&mut g, 260.0); let g = norme(g, 1.0);
    let r = (0..n).map(|i| { let t = i as f32 / HZ as f32; let c = ((t * 0.8).fract() - 0.3) / 0.13; let e = (-c * c).exp(); let f = 610.0 + 70.0 * (t * 0.8).fract(); g[i] * 0.75 + 0.07 * e * ((std::f32::consts::TAU * f * t).sin() + 0.5 * (std::f32::consts::TAU * f * 2.02 * t).sin()) }).collect();
    let roues = boucle(norme(r, 0.7), HZ);
    let n = HZ * 7;
    let mut f = souffle(n, 83); doux(&mut f, 500.0); let mut f = norme(f, 0.25);
    for k in 0..90 { let i = (hasard(k, 1, 84) * (n - 900) as f64) as usize; let g = 0.2 + 0.8 * hasard(k, 2, 84).powi(3) as f32; for j in 0..700 { f[i + j] += g * (hasard(j as i64, k, 85) as f32 * 2.0 - 1.0) * (-(j as f32) / 90.0).exp(); } }
    let feu = boucle(norme(f, 0.8), HZ);
    let mut e = souffle(HZ * 8, 86); doux(&mut e, 1500.0); let mut e2 = e.clone(); doux(&mut e2, 250.0); for (x, y) in e.iter_mut().zip(e2) { *x -= y; }
    let eau = boucle(norme(e, 0.6), HZ);
    for (b, s) in [(Boucle::Vent, vent), (Boucle::Roues, roues), (Boucle::Feu, feu), (Boucle::Eau, eau)] {
        c.spawn((AudioPlayer(a.add(wav(&s))), PlaybackSettings::LOOP.with_volume(Volume::Linear(0.0)), b));
    }
}
pub fn joue(c: &mut Commands, s: &Handle<AudioSource>, vol: f32, vitesse: f32) {
    c.spawn((AudioPlayer(s.clone()), PlaybackSettings::DESPAWN.with_volume(Volume::Linear(vol)).with_speed(vitesse)));
}
