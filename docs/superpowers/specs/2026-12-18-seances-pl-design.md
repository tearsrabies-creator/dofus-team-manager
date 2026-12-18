# Séances de PL — conception

Date : 2026-12-18. Maquette de référence validée avec l'utilisateur (HTML interactive, hors dépôt) ; ce document en reprend toutes les décisions.

## Intention

En PL (power leveling), des clients — personnages d'autres joueurs, **jamais** des fenêtres présentes sur le PC — paient un nombre de combats. L'utilisateur veut suivre qui a payé combien, décompter un combat pour tout le monde d'un seul clic (ou d'un raccourci) pendant la séance, savoir combien il a gagné et combien il devrait rendre s'il arrête, et garder une trace écrite de tout.

## Objectifs

- Saisie manuelle des clients (nom libre), de leurs combats payés et de leur prix.
- « Combat terminé » : −1 combat pour chaque client à qui il en reste, depuis l'onglet, le bandeau PL ou un raccourci clavier global.
- Suivi de l'argent : encaissé, gagné, à rendre.
- Un journal lisible, à l'écran et dans un fichier `pl.log`.
- Un second bandeau, « bandeau PL », utilisable en même temps que le bandeau des comptes, avec les mêmes possibilités de disposition.

## Non-objectifs

- Aucune détection automatique des combats ni des clients (pas de lecture du jeu, du réseau ni de la mémoire, conformément à l'esprit du projet).
- Pas d'historique multi-sessions consultable dans l'application (le fichier `pl.log` en tient lieu).
- Pas de prix affiché dans le bandeau PL, pas de « à rendre » dans le bandeau PL.

## Anti-objectifs

- Le bandeau PL ne doit jamais voler le focus au jeu, sauf pendant la saisie d'un nouveau client.
- Une séance en cours ne doit jamais être perdue (fermeture, plantage, redémarrage, mise à jour).
- Un clic de trop sur « Combat terminé » ne doit pas être irréversible.

## Approches envisagées

1. **Onglet « PL » + second bandeau indépendant (retenue).** Nouvelle fenêtre Tauri `pl-pip`, construite comme `pip` (non activable, toujours au premier plan, sans barre des tâches), qui réutilise la logique de disposition existante. Les deux bandeaux coexistent. Choisie par l'utilisateur.
2. Ajouter les clients PL dans le bandeau existant : écartée, elle mélange deux usages et rend le bandeau des comptes illisible.
3. Gestion PL seulement dans la fenêtre principale, sans bandeau : écartée, elle oblige à rouvrir l'application entre deux combats.

## Ce qui a été décidé

### Modèle et règles d'argent

- **Prix d'un combat** : un prix global de la séance, modifiable à tout moment.
- **Prix unitaire par client** : par défaut, un client suit le prix d'un combat. On peut lui donner un prix perso ; vider le champ, ou y remettre le prix d'un combat, le fait revenir au défaut. Un client qui suit le défaut voit ses futurs achats suivre les changements du prix d'un combat.
- **Les combats déjà payés gardent le prix auquel ils ont été payés.** Chaque achat (ajout, +1, +5) crée un lot `{ nombre, prix unitaire au moment de l'achat }`. Un combat terminé consomme le lot le plus ancien (FIFO).
- **Encaissé** = somme des lots achetés (y compris ceux déjà consommés), moins ce qui a été rendu aux clients retirés. **Gagné** = somme des prix des combats consommés. **À rendre** = somme des lots restants des clients présents (nombre × prix).
- Encaissé et gagné sont des **totaux de séance gardés à part**, et non recalculés à partir des clients présents : retirer un client ne les efface pas (décision de l'utilisateur).
- Ajouter un client dont le nom existe déjà (sans tenir compte de la casse) revient à lui ajouter des combats. Un prix tapé dans le formulaire devient alors son prix unitaire (le changement est noté dans l'entrée « Paiement ») ; sans prix tapé, il garde le sien (décision de l'utilisateur, après la première version).
- **Correction (−)**, dans l'onglet seulement : retire un combat payé par erreur, en prenant le lot le plus récent ; l'encaissé baisse d'autant.
- **Annuler (↶)** : annule le dernier « combat terminé », et peut remonter plusieurs combats en arrière. Ce n'est pas une annulation générale des autres actions. _(Choix du concepteur)_ L'annulation rend exactement les combats consommés, avec leur prix d'origine, aux clients encore présents, même après des paiements, des corrections ou des changements de prix intervenus depuis ; un client retiré entre-temps est ignoré. Gagné baisse d'autant.
- **Retirer un client (✕)** : demande une confirmation s'il lui reste des combats, en affichant ce qui est à rendre. Dans l'onglet, c'est une confirmation classique. _(Choix du concepteur)_ Dans le bandeau PL, qui ne doit pas prendre le focus, le ✕ devient « ✕ ? » et un second clic sur la même case confirme ; ce mode s'annule au bout de quelques secondes ou en cliquant ailleurs.
- **Retirer un client à qui il reste des combats = on le rembourse** (décision de l'utilisateur). Ses combats déjà faits restent dans gagné, l'encaissé baisse du montant rendu, et le journal note le montant à rendre.
- **Fin de session** : écrit le bilan dans le journal (encaissé, gagné, à rendre, plus une ligne par client à qui il reste des combats, avec son montant à rendre), puis vide la liste des clients, l'historique d'annulation et les totaux de séance. _(Choix du concepteur)_ Le prix d'un combat est gardé pour la séance suivante.
- Un client à 0 combat reste affiché, grisé, avec la mention « terminé », jusqu'à ce qu'on le retire.

### Onglet « PL » (fenêtre principale)

Ajouté entre « Bandeau » et « Apparence ». De haut en bas :

1. Case **« PL actif (affiche le bandeau PL) »** : cochée, elle affiche le bandeau PL **en permanence**, que l'application soit ouverte ou masquée ; décochée, elle le cache (décision de l'utilisateur).
2. **Séance** : champ « Prix d'un combat … kamas » ; trois compteurs : encaissé, gagné (combats faits), à rendre si fin.
3. **Clients** : en-têtes (Client, Prix unitaire, À rendre, Reste). Pour chaque ligne : nom, champ prix unitaire (gris italique quand il suit le défaut), à rendre, −, reste, +1, +5, ✕. Formulaire d'ajout : nom, nombre de combats (5 par défaut), prix (vide = prix d'un combat, affiché en indication), « + Ajouter » (Entrée valide).
4. **Actions** : « ⚔ Combat terminé » (désactivé s'il ne reste aucun combat), « ↶ Annuler » (désactivé sans historique), « Fin de session ». En dessous, le champ du raccourci « combat terminé », avec le même composant que les autres raccourcis.
5. **Journal** : titre « Journal — aussi écrit dans pl.log ». « pl.log » est un lien qui ouvre l'Explorateur Windows sur son dossier, avec le fichier sélectionné. Une case « Afficher l'heure ». Une zone d'environ six lignes de haut, avec une barre de défilement, qui défile jusqu'au dernier message.

### Journal

Chaque entrée comporte un horodatage, un **titre coloré selon son type**, un détail éventuel sur la même ligne, puis **une sous-ligne par client** (toujours sur une nouvelle ligne, avec une puce).

| Type                        | Titre                                      | Sous-lignes                                         |
| --------------------------- | ------------------------------------------ | --------------------------------------------------- |
| nouveau client              | Nouveau client                             | « Nom : N combats à P k [(prix perso)] (total) »    |
| paiement (+1, +5, ré-ajout) | Paiement                                   | « Nom : +N combats à P k (total), reste R combats » |
| fin de combat               | Fin de combat — reste :                    | une par client : « Nom : R combats »                |
| annulation                  | Combat annulé — reste :                    | idem                                                |
| prix global                 | Prix d'un combat A → B                     | clients qui suivent le défaut, s'il y en a          |
| prix unitaire               | Prix unitaire — Nom : A → B                | —                                                   |
| correction                  | Correction                                 | « Nom : −1 combat, reste R »                        |
| client retiré               | Client retiré                              | « Nom [: R combats non faits, X à rendre] »         |
| fin de session              | Fin de session — encaissé, gagné, à rendre | une par client restant avec son montant à rendre    |

Les couleurs des titres sont fixes (vert, bleu, orange, gris, violet, jaune, rouge, turquoise), en une version jour et une version nuit, lisibles avec les 7 palettes. Accords au singulier et au pluriel (« 1 combat », « 2 combats »). Montants en kamas avec séparateur de milliers français, suffixe « k ».

**Fichier `pl.log`** : `%LOCALAPPDATA%\com.dofusteammanager.desktop\logs\pl.log`, à côté de `crash.log`. Texte brut UTF-8, en ajout seul, la même entrée que l'écran, avec la date complète dans l'horodatage :

```
[2026-12-18 14:10:43] Fin de combat — reste :
    • Tartenpion : 4 combats
    • Bidule : 0 combat
```

La case « Afficher l'heure » ne concerne que l'écran ; le fichier a toujours l'horodatage.

### Bandeau PL

- Fenêtre séparée, toujours au premier plan, non activable (comme `pip`), qui coexiste avec le bandeau des comptes. Visible en permanence quand « PL actif » est coché, indépendamment du bandeau des comptes : elle ne suit pas le cycle « ouvert au masquage, fermé au retour » du bandeau des comptes.
- Contenu : poignée ⠿, « PL », ⚔✓ (combat terminé), ↶ (annuler), ⇆ / ⇅ (orientation), ⤢ (afficher l'application) ; une case par client : nom, reste, +1, +5, ✕ ; « + client » ; en bas, « gagné X k ».
- **« + client »** : remplace le bouton par un champ nom, un nombre (5 par défaut) et ↵. Entrée valide, Échap annule. **Le bandeau devient activable uniquement le temps de cette saisie**, puis redevient non activable et rend le focus à la fenêtre précédente.
- **Disposition : mêmes règles que le bandeau des comptes.** Orientation horizontale ou verticale. En étirant le bord perpendiculaire, les clients se répartissent sur plusieurs colonnes (en vertical) ou rangées (en horizontal). La fenêtre se recolle à son contenu au relâchement. Un double-clic sur ⠿ revient à une seule ligne. Chaque orientation garde son nombre de lignes. Ce sont des préférences propres au bandeau PL, distinctes de celles du bandeau des comptes.
- Suit la palette et le mode jour / nuit de l'onglet Apparence, comme les autres fenêtres.

### Onglet « Bandeau »

En haut, un sélecteur **« Comptes | PL »** choisit le bandeau réglé. Les sections Aperçu (étirable) et Disposition (orientation, répartition, « Tailles par défaut ») s'appliquent au bandeau choisi. La section Affichage (ouverture quand l'application est masquée) ne concerne que le bandeau des comptes : en mode PL, elle est remplacée par un rappel que le bandeau PL s'affiche avec la case « PL actif » de l'onglet PL.

### Raccourci « combat terminé »

Un raccourci clavier global configurable, vide par défaut, avec la même syntaxe, le même composant de saisie et les mêmes règles que les autres : actif seulement quand Dofus ou l'application est au premier plan, coupé par l'interrupteur, compatible avec « distinguer gauche et droite ». Il agit comme ⚔✓.

### Persistance

- L'état de la séance (prix d'un combat, clients avec prix perso et lots, totaux encaissé et gagné, historique d'annulation, « PL actif ») est enregistré sur disque à chaque modification et relu au lancement. Une séance en cours survit donc à une fermeture ou à un plantage.
- Le raccourci « combat terminé » va dans `config.json` avec les autres raccourcis.
- Les préférences d'affichage (disposition du bandeau PL, « Afficher l'heure ») vont dans le stockage du navigateur intégré, comme les préférences actuelles.
- Les trois surfaces (onglet, bandeau PL, raccourci) agissent sur un seul état, et toutes se mettent à jour quand l'une le modifie.

## Contraintes

- Tauri 2, interface TypeScript sans framework (Vite), logique système en Rust. La CSP interdit les styles en ligne en production (`style-src 'self'`) : les dispositions dynamiques passent par des classes ou des propriétés CSS posées par script, comme dans le code existant.
- Respecter les principes « Ne pas gêner le jeu » du README : rien ne tourne en boucle, aucun appel bloquant.
- Tout le texte de l'interface est en français ; le code et les commentaires suivent le style pédagogique existant.
- Mettre à jour le README (fonctionnalités, configuration, emplacement de `pl.log`).

## Laissé au constructeur

- Le format et le nom du fichier d'état de la séance, et le choix du côté qui en est propriétaire (Rust ou interface).
- La façon de partager l'état entre les fenêtres (événements Tauri, comme `config-changed`).
- La factorisation du code de disposition entre les deux bandeaux.
- La rotation de `pl.log` s'il grossit, sur le modèle de `crash.log` ou sans rotation.
- Le choix des icônes, les infobulles et les textes d'aide, dans le ton de l'existant.
