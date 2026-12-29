# Consignes du projet

## Nom des branches (branch-naming)

Une branche porte un nom qui décrit le développement réalisé, jamais un nom généré (`claude/vibrant-carson-90fnad`). Si la session démarre sur une branche au nom généré, la renommer avant le premier envoi.

Format : `<type>/<sujet>`, en français, en minuscules, sans accents, mots séparés par des tirets.

- `feat/` : nouvelle fonction (`feat/plans-de-combat`)
- `fix/` : correction (`fix/taille-fenetre-au-lancement`)
- `chore/` : dépendances, CI, documentation, outillage

## Messages de commit (commit-message-writing)

En français, toujours avec une description, même pour un petit changement :

- un titre court : `Domaine : ce qui change` (`Bandeau : …`, `PL : …`, `CI : …`) ;
- une ligne vide ;
- une description de ce qui est fait et pourquoi (pour une correction : la cause, puis la solution).

## Intégration dans main (pull requests)

Jamais d'envoi direct sur `main` : tout changement passe par une pull request, même petit.

1. Créer une branche depuis `main` à jour, avec un sujet par branche.
2. Avant l'envoi, lancer les vérifications du README (« Qualité du code ») qui concernent le changement.
3. Ouvrir la pull request vers `main`, en français : un titre comme celui d'un commit, puis ce qui change, pourquoi, et comment c'est vérifié (en disant ce qui ne l'a pas été, par exemple sous Windows).
4. Fusionner une fois les vérifications GitHub au vert et avec l'accord de l'utilisateur.
5. Supprimer la branche fusionnée.

Fusionner ne publie rien : une version ne sort que sur demande, avec une étiquette `v…` (voir « Publier une version » dans le README).
