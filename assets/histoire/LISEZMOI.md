# Écrire l'histoire

Le fichier `voyage1.txt` s'ouvre avec n'importe quel éditeur de texte. Le jeu le relit à chaque lancement.
S'il contient une erreur, le jeu indique la ligne en cause et utilise l'histoire d'origine.

    :: nom_de_scene | quand=640 | si=compagnon !refus | fragile=autre_scene
    MAUR> Une phrase dite par Maur.
    MOI> Une phrase dite par le marcheur.
    *> Une pensée ou un détail, sans personnage.
    ... 3
    ? Une réponse possible => scene_suivante
    ? Une autre réponse => autre_scene
    ~ => scene_si_on_se_tait
    ! confiance+1
    => scene_suivante

- `quand=` : la scène démarre après ce nombre de mètres (le voyage en fait 1960).
- `si=` : il faut toutes ces marques. `!marque` veut dire « sans cette marque », `confiance>=2` compare un nombre.
- `fragile=` : si la charrette coupe la parole, la phrase n'est pas reprise. On passe à cette autre scène.
- `...` : un silence, en secondes.
- `!` : pose une marque, ou ajoute à un nombre.
- Une scène sans `quand` ni `si` n'est jouée que si une autre l'appelle.
- `#` en début de ligne : une note pour toi, ignorée par le jeu.

Marques posées par le jeu : `caisse_chargee`, `caisse_perdue`, `charge_prete`, `camp` (on s'est assis au feu),
`repart` (on a quitté le camp), `arrive`. Marques attendues par le jeu : `aide`, `compagnon`, `en_route`,
`maur_part`, `veillee_finie`, `fin`.
