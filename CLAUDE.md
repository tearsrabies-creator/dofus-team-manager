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
