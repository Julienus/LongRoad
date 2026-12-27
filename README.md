# La Longue Route

Un jeu de marche médiéval en 3D low poly. On tire une charrette sur de longues routes, on y charge
de vraies marchandises, et on parle avec ceux qu'on rencontre.

Premier voyage : de Brumeval à Haute-Garde, 2 km, environ 35 minutes. La nuit tombe en route.

## Commandes

| Touche | Action |
|---|---|
| Z Q S D | marcher |
| Souris, molette | regarder, reculer la vue |
| E | prendre, poser, tirer la charrette, s'asseoir |
| F | arrimer un objet (4 cordes), ou défaire sa corde |
| R | tourner l'objet porté |
| Espace | marche automatique |
| Maj | courir, ou forcer dans la boue et les montées |
| 1 2 3 | répondre. Se taire est aussi une réponse |
| Échap | pause |

Sur téléphone Android : pouce gauche pour marcher, pouce droit pour regarder, et des boutons qui changent
selon la situation.

Le voyage s'enregistre à la rencontre et au feu de camp.

## Lancer le jeu

Il faut une carte graphique compatible Vulkan, DirectX 12 ou Metal.

- Version prête : [Version d'essai](https://github.com/Julienus/LongRoad/releases/tag/essai), refaite à chaque envoi du code.
- Android 8 ou plus : même endroit, `La-Longue-Route-Android`. Il est signé avec une clé d'essai publique,
  à remplacer avant toute diffusion. L'histoire y est figée à la compilation.
- Depuis le code : installer [Rust](https://rustup.rs), puis `cargo run --release`.

## Modifier l'histoire

Tout le texte est dans `assets/histoire/voyage1.txt` (dossier `histoire/` à côté du jeu dans la version prête).
Le format est expliqué dans `assets/histoire/LISEZMOI.md`. Aucune connaissance en code n'est nécessaire.

## Organisation du code

- `coeur/` : les règles, sans affichage (terrain, physique, charrette, récit, sauvegarde).
- `coeur/tests/voyage.rs` : des voyages entiers simulés. `cargo test --release -p coeur`.
- `src/` : l'image, le son et l'interface. Formes et sons sont fabriqués par le code.

Moteur : [Bevy](https://bevy.org). Physique : [Rapier](https://rapier.rs). Police : EB Garamond (licence OFL).
