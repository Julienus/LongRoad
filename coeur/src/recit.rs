//! Lecture du fichier d'histoire (`assets/histoire/*.txt`) et déroulement des dialogues.
//! Le format est expliqué dans `assets/histoire/LISEZMOI.md`.
use std::collections::HashMap;

#[derive(Clone, Debug)]
pub enum Pas {
    Dit { qui: String, texte: String },
    Choix(Vec<(String, String)>, Option<String>),
    Pose(String, i32),
    Pause(f32),
    Va(String),
}
#[derive(Clone, Debug, Default)]
pub struct Scene {
    pub id: String,
    pub quand: Option<f64>,
    pub si: Vec<String>,
    pub fragile: Option<String>,
    pub pas: Vec<Pas>,
}
#[derive(Default)]
pub struct Recit {
    pub scenes: Vec<Scene>,
    pub marques: HashMap<String, i32>,
    pub jouees: Vec<String>,
    en_cours: Option<(usize, usize)>,
    reprise: Option<(usize, usize)>,
    pub ligne: Option<(String, String)>,
    pub choix: Vec<(String, String)>,
    silence: Option<String>,
    minuteur: f32,
    pub duree_choix: f32,
    /// secondes totales de parole, pour équilibrer un voyage
    pub parole: f32,
}

pub fn lire(texte: &str) -> Result<Vec<Scene>, String> {
    let mut scenes: Vec<Scene> = Vec::new();
    for (n, brute) in texte.lines().enumerate() {
        let l = brute.trim();
        let err = |m: &str| Err(format!("Histoire, ligne {} : {m} → « {l} »", n + 1));
        if l.is_empty() || l.starts_with('#') { continue; }
        if let Some(t) = l.strip_prefix("::") {
            let mut parts = t.split('|').map(str::trim);
            let mut s = Scene { id: parts.next().unwrap_or("").into(), ..Default::default() };
            if s.id.is_empty() { return err("il manque le nom de la scène"); }
            for p in parts {
                match p.split_once('=') {
                    Some(("quand", v)) => match v.trim().parse() { Ok(v) => s.quand = Some(v), Err(_) => return err("distance illisible") },
                    Some(("si", v)) => s.si = v.split_whitespace().map(String::from).collect(),
                    Some(("fragile", v)) => s.fragile = Some(v.trim().into()),
                    _ => return err("réglage inconnu (attendu : quand=, si=, fragile=)"),
                }
            }
            if scenes.iter().any(|x| x.id == s.id) { return err("ce nom de scène existe déjà"); }
            scenes.push(s);
            continue;
        }
        let Some(s) = scenes.last_mut() else { return err("texte avant la première scène « :: »") };
        if let Some(t) = l.strip_prefix("=>") { s.pas.push(Pas::Va(t.trim().into())); }
        else if l.starts_with('?') || l.starts_with('~') {
            let silence = l.starts_with('~');
            let t = &l[1..];
            let Some((a, b)) = t.split_once("=>") else { return err("il manque « => scène » après le choix") };
            if !matches!(s.pas.last(), Some(Pas::Choix(..))) { s.pas.push(Pas::Choix(vec![], None)); }
            if let Some(Pas::Choix(v, sil)) = s.pas.last_mut() {
                if silence { *sil = Some(b.trim().into()); } else { v.push((a.trim().into(), b.trim().into())); }
            }
        } else if let Some(t) = l.strip_prefix('!') {
            let t = t.trim();
            let (nom, v) = match t.split_once('+') { Some((a, b)) => (a, b.trim().parse().unwrap_or(1)), None => (t, 1) };
            s.pas.push(Pas::Pose(nom.trim().into(), v));
        } else if let Some(t) = l.strip_prefix("...") {
            s.pas.push(Pas::Pause(t.trim().parse().unwrap_or(2.0)));
        } else if let Some((q, t)) = l.split_once('>') {
            s.pas.push(Pas::Dit { qui: q.trim().into(), texte: t.trim().into() });
        } else { return err("ligne non comprise"); }
    }
    let ids: Vec<&str> = scenes.iter().map(|s| s.id.as_str()).collect();
    for s in &scenes {
        let mut buts: Vec<&String> = s.fragile.iter().collect();
        for p in &s.pas {
            match p {
                Pas::Va(b) => buts.push(b),
                Pas::Choix(v, sil) => { buts.extend(v.iter().map(|x| &x.1)); buts.extend(sil.iter()); }
                _ => {}
            }
        }
        for b in buts { if !ids.contains(&b.as_str()) { return Err(format!("Histoire, scène « {} » : la scène « {b} » n'existe pas", s.id)); } }
    }
    Ok(scenes)
}

impl Recit {
    pub fn nouveau(texte: &str) -> Result<Self, String> { Ok(Recit { scenes: lire(texte)?, ..Default::default() }) }
    pub fn marque(&self, m: &str) -> i32 { self.marques.get(m).copied().unwrap_or(0) }
    pub fn a(&self, m: &str) -> bool { self.marque(m) > 0 }
    pub fn pose(&mut self, m: &str, v: i32) { self.marques.insert(m.into(), v); }
    pub fn libre(&self) -> bool { self.en_cours.is_none() }
    pub fn scene(&self) -> Option<&str> { self.en_cours.map(|(s, _)| self.scenes[s].id.as_str()) }
    fn vrai(&self, c: &str) -> bool {
        if let Some(c) = c.strip_prefix('!') { return !self.vrai(c); }
        if let Some((a, b)) = c.split_once(">=") { return self.marque(a) >= b.parse().unwrap_or(1); }
        self.a(c)
    }
    pub fn lance(&mut self, id: &str) {
        if let Some(i) = self.scenes.iter().position(|s| s.id == id) {
            if !self.jouees.iter().any(|j| j == id) { self.jouees.push(id.into()); }
            self.en_cours = Some((i, 0));
            self.choix.clear();
            self.ligne = None;
            self.minuteur = 0.0;
        }
    }
    /// Un ennui avec la charrette coupe la parole. La phrase sera reprise, ou perdue si la scène est fragile.
    pub fn interrompt(&mut self, incident: &str) {
        let dispo = |r: &Recit| r.scenes.iter().any(|s| s.id == incident && s.si.iter().all(|c| r.vrai(c)));
        if !dispo(self) { return; }
        if let Some((s, p)) = self.en_cours {
            if self.scenes[s].id.starts_with("incident") || !self.choix.is_empty() { return; }
            self.reprise = match &self.scenes[s].fragile {
                Some(f) => self.scenes.iter().position(|x| &x.id == f).map(|i| (i, 0)),
                None => Some((s, p.saturating_sub(1))),
            };
        }
        self.lance(incident);
    }
    pub fn choisit(&mut self, n: usize) {
        if let Some((_, b)) = self.choix.get(n).cloned() { self.lance(&b); }
    }
    pub fn avance(&mut self, dt: f32, d: f64) {
        if self.en_cours.is_none() {
            self.minuteur -= dt;
            if self.minuteur > 0.0 { return; }
            if let Some((s, p)) = self.reprise.take() {
                self.en_cours = Some((s, p));
                self.minuteur = 0.0;
                return;
            }
            let id = self.scenes.iter().find(|s| {
                (s.quand.is_some_and(|q| d >= q) || (s.quand.is_none() && !s.si.is_empty() && !s.id.starts_with("incident")))
                    && !self.jouees.contains(&s.id) && s.si.iter().all(|c| self.vrai(c))
            }).map(|s| s.id.clone());
            if let Some(id) = id { self.lance(&id); }
            return;
        }
        self.minuteur -= dt;
        if self.ligne.is_some() { self.parole += dt; }
        if self.minuteur > 0.0 { return; }
        if !self.choix.is_empty() {
            // ne rien répondre est aussi une réponse
            match self.silence.take() { Some(s) => self.lance(&s), None => self.minuteur = 1.0 }
            return;
        }
        if self.ligne.take().is_some() { self.minuteur = 0.35; return; }
        let (s, p) = self.en_cours.unwrap();
        let Some(pas) = self.scenes[s].pas.get(p).cloned() else {
            self.en_cours = None;
            self.minuteur = if self.reprise.is_some() { 2.5 } else { 1.2 };
            return;
        };
        self.en_cours = Some((s, p + 1));
        match pas {
            Pas::Dit { qui, texte } => {
                self.minuteur = 1.5 + texte.chars().count() as f32 * 0.062;
                self.ligne = Some((qui, texte));
            }
            Pas::Choix(v, sil) => { self.choix = v; self.silence = sil; self.minuteur = 14.0; self.duree_choix = 14.0; }
            Pas::Pose(m, v) => { *self.marques.entry(m).or_insert(0) += v; }
            Pas::Pause(t) => self.minuteur = t,
            Pas::Va(b) => self.lance(&b),
        }
    }
    pub fn temps_choix(&self) -> f32 { (self.minuteur / self.duree_choix.max(0.1)).clamp(0.0, 1.0) }
}
