# Plans de combat — conception

Date : 2026-12-21. Maquette de référence montrée à l'utilisateur : `2026-12-21-plans-de-combat-maquette.html` (HTML cliquable, avec son plan Zuhul ; antérieure aux retours du 2026-12-22 sur les noms et le premier écran). Ce document reprend les décisions prises avec lui. Les points marqués _(choix du concepteur)_ n'ont pas été discutés et peuvent être revus.

## Intention

L'utilisateur prépare des combats difficiles en multicompte (premier cas : le boss Zuhul) avec un plan écrit : pour chaque tour et chaque personnage, quelques actions à faire (« Sram T1 : Guet-apens sur les 2 mobs, Brume, dps sur le mob le plus bas en PV »). En combat, avec 4 fenêtres à lui et les 4 personnages d'un ami sur un autre PC, il perd le fil.

Il veut que Dofus Team Manager (DTM) lui montre, dans un bandeau toujours visible, **ce que doit faire le personnage dont c'est le tour**, puis passe tout seul au personnage suivant et au tour suivant. Il veut aussi **partager un plan** avec l'ami qui joue le combat avec lui, puis plus tard avec d'autres utilisateurs de DTM.

Il filme ses combats pour les analyser : le plan s'améliore d'une tentative à l'autre (« v1 à tester »). L'édition doit donc être rapide, y compris en collant ses notes telles qu'il les écrit.

Pour l'instant, **l'utilisateur est seul à créer des plans** ; ses coéquipiers les reçoivent et les suivent. Faciliter la création pour d'autres viendra dans un second temps.

**Principe d'interface (demande de l'utilisateur, 2026-12-22) : accompagner, ne pas perdre.** L'UX compte autant que le fond. Chaque écran montre peu de choses à la fois, dit quoi faire ensuite quand il est vide, et s'appuie sur ce que DTM affiche déjà : les **symboles de classe** de DTM (`public/classes/*.png`) partout où une classe apparaît, et les **noms des personnages** à côté pour qu'on sache tout de suite qui fait quoi.

**Retours du 2026-12-24** (ils l'emportent sur la suite du document) :

- Les noms des personnages sont **optionnels**. Un rôle sans nom est à moi si un de mes personnages connectés a cette classe ; « C'est moi » permet de corriger.
- Le contenu des plans viendra plus tard, vidéo à l'appui. D'ici là, on travaille avec des actions bidon.
- Les parties PL et Combats se masquent avec des cases « Fonctions affichées », dans une seule application, pour les joueurs qui ne veulent que la partie groupe.

## Objectifs

- Créer, modifier, dupliquer et supprimer des **plans de combat** : un ordre de jeu (des rôles), et pour chaque tour, des actions par rôle plus des consignes pour tous.
- Remplir un plan en **collant des notes** au format de l'utilisateur.
- Pendant un combat, un **bandeau combat** qui met en avant les actions du rôle qui joue et annonce la suite.
- **Suivi automatique des tours** grâce au focus que Dofus donne à la fenêtre du personnage dont c'est le tour, avec correction manuelle à tout moment.
- **Partager un plan** par un code texte à copier-coller (Discord…) ou par un fichier, et importer ceux des autres.

## Non-objectifs

- Aucune lecture du jeu, de sa mémoire ni du réseau, et aucune touche envoyée au jeu : DTM se fie seulement au changement de fenêtre au premier plan, comme aujourd'hui (esprit du projet).
- Pas de catalogue public de plans dans cette version. Le format du code est prévu pour qu'un catalogue (par exemple un dépôt GitHub de plans) puisse venir plus tard sans le changer.
- Pas de suivi des tours des personnages d'un autre joueur : ils sont affichés d'après le plan, sans détection. L'autre joueur peut avoir son propre DTM avec le même plan.
- Pas de conseils générés : le plan ne contient que ce que l'utilisateur y écrit.
- Pas d'automatisation du combat (passer le tour, lancer un sort…) : ce serait du botting.

## Anti-objectifs

- Le bandeau combat ne doit **jamais voler le focus** au jeu (même règle que les deux bandeaux existants).
- Un plan reçu ne doit **jamais pouvoir exécuter** quoi que ce soit : c'est du texte, affiché comme du texte.
- L'interface ne doit jamais **noyer l'utilisateur** : pas d'écran rempli d'options, pas de réglage obligatoire avant de pouvoir s'en servir.
- Une erreur de comptage des tours ne doit jamais être difficile à rattraper.
- Une modification de plan ne doit jamais être perdue (fermeture, plantage, mise à jour).

## Approches envisagées

**Où le construire**

1. **Dans DTM : onglet « Combats » et troisième bandeau (retenue).** DTM reconnaît déjà les fenêtres Dofus, le personnage et sa classe, il est prévenu des changements de premier plan, et il sait afficher des bandeaux qui ne prennent pas le focus. Choisie par l'utilisateur.
2. Projet à part : il faudrait tout refaire (fenêtres, premier plan, bandeau). Écartée.
3. Reprendre « Dofus Dungeon Companion » (même idée, pitch d'avril 2026) : ce n'est qu'un squelette Tauri + React vide, sans détection. Écartée ; son pitch reste une source d'idées (objectifs cochables, priorités) pour plus tard.

**Comment partager**

1. **Code texte à copier-coller, plus un fichier (retenue).** Rien à héberger, marche tout de suite entre deux joueurs. Choisie par l'utilisateur.
2. Catalogue partagé dans un dépôt GitHub : sans serveur, mais il faut relire chaque plan proposé. Pour plus tard.
3. Site en ligne avec comptes, recherche, votes : hébergement, données personnelles, modération. Écartée.

## Ce qui a été décidé

### Rôles et attribution

- Un plan décrit des **rôles** : chacun a une **classe** (une des 19 classes de `src/classes.ts`, montrée par son symbole) et le **nom du personnage** qui la joue (« Sram — NomDuSram »). Le nom est facultatif : sans lui, le rôle s'affiche « Cra 1 », « Cra 2 ». **L'ordre des rôles est l'ordre de jeu** (initiative). On le change en glissant les rôles par leur poignée ⠿, comme la liste des fenêtres.
- Partout (onglet, grille, bandeau), un rôle s'affiche **symbole de classe + nom du personnage**, la classe en texte seulement s'il n'y a pas de nom.
- **« À moi » se déduit du nom** : un rôle dont le nom est celui d'un de mes personnages connus de DTM est à moi (orange) ; les autres sont à un coéquipier (bleu). Rien à régler : sur le PC de l'ami, ses propres personnages deviennent « à lui » de la même façon avec le même plan. _(choix du concepteur)_
- Un rôle sans nom, ou dont le nom n'est pas reconnu, peut être relié à la main à un de mes personnages (liste de mes persos de cette classe). Ce lien manuel est local et ne part pas dans le partage. _(choix du concepteur)_

### Contenu d'un tour

- Pour chaque tour : une liste d'actions par rôle (une action par ligne, texte libre) et une liste de **consignes pour tous** (« T7 : booster les persos qui vont en prison »).
- Les tours sans rien sont simplement vides. Le plan va jusqu'au dernier tour rempli ; « + Tour » en ajoute un.
- Au-delà du dernier tour du plan, le bandeau continue de compter et indique « Rien de prévu pour ce tour ».

### Onglet « Combats » (fenêtre principale)

Ajouté entre « PL » et « Apparence ». De haut en bas :

**Premier contact** : sans aucun plan, l'onglet ne montre qu'une phrase d'explication et deux gros boutons, « Coller mes notes » (le chemin conseillé) et « Plan vide », plus « Importer un plan reçu ». Coller des notes crée le plan, ses rôles dans l'ordre d'apparition et ses tours ; il reste à vérifier l'ordre et ajouter les noms. _(choix du concepteur)_

Avec au moins un plan, de haut en bas :

1. **Plan** : liste des plans, avec Nouveau, Renommer, Dupliquer, Supprimer (confirmation). Case **« Combat en cours (affiche le bandeau combat) »**.
2. **Ordre de jeu** : les rôles dans l'ordre, chacun avec le symbole de sa classe et le nom du personnage (orange = à moi, bleu = coéquipier). Le nom se tape sur place ; pour mes rôles, DTM propose les noms de mes personnages de cette classe. Ajouter (on choisit la classe parmi les symboles), retirer un rôle.
3. **Actions par tour** : une grille, tours en lignes, rôles en colonnes (en-tête : symbole + nom), plus une colonne « Tous ». Chaque case se modifie sur place. La case du rôle qui joue au tour en cours est surlignée pendant un combat.
4. **Importer des notes** : une zone où coller ses notes telles qu'on les écrit, puis « Remplir le tableau ». Une ligne se lit `[numéro.] Classe Tn [:] texte` ou `[numéro.] [Tous] Tn [:] texte`. Le numéro en tête (« 1. », « 10. ») est ignoré, les deux-points sont facultatifs, et une ligne `Tn texte` sans classe est une consigne pour tous (« T7 Booster les persos qui vont en prison »). Le texte est coupé en plusieurs actions seulement sur les « ; » : les « + », « & » et virgules restent dans l'action, car ils lient souvent des gestes d'un même enchaînement ; on affine ensuite dans la grille. _(choix du concepteur)_ Le plan Zuhul de l'utilisateur (ses notes du 2026-12-20) doit s'importer sans aucune ligne illisible : c'est le premier cas de test. Le nom de classe accepte les abréviations courantes (Elio, Enu, Hupper, Panda, Sadi, Osa, Eca, Steam, Roub, Ougi, Forge…) sans tenir compte de la casse ni des accents ; le nom d'un personnage du plan est accepté à la place de la classe. Si deux rôles ont la même classe (deux Cra), les lignes d'un même tour leur sont données dans l'ordre où elles apparaissent. Une classe absente du plan crée un rôle à la fin. Les lignes illisibles sont signalées, pas ignorées en silence. L'import **ajoute** aux cases existantes. _(choix du concepteur)_
5. **Partager** : « Copier le code du plan », « Enregistrer en fichier… », « Importer un code ou un fichier… ».

### Bandeau combat

Une troisième fenêtre Tauri, `combat-pip`, construite comme `pl-pip` : non activable, toujours au premier plan, sans barre des tâches. Elle est visible quand « Combat en cours » est coché. Elle s'étire et se place à la souris comme les autres bandeaux (préférence de l'utilisateur : pas de champs numériques), mais reste verticale. _(choix du concepteur)_

De haut en bas :

- **En-tête** : poignée ⠿, « Nom du plan · Tour n », ◀ (tour précédent), ▶ (tour suivant), ↺ (nouveau combat : retour au tour 1, cases décochées), ✕ (fin du combat : décoche « Combat en cours »).
- **Consignes pour tous** du tour, bien visibles.
- **Le rôle qui joue** : grand symbole de classe, nom du personnage, étiquette « À TOI », puis ses actions. Un clic sur une action la coche ou la décoche, sans prendre le focus. Les coches sont oubliées au nouveau combat.
- **La suite**, jusqu'à mon prochain rôle : chaque rôle d'un coéquipier, en bleu (symbole + nom), avec ses actions de ce tour ; puis « Ensuite, toi : symbole + nom » avec sa première action. Si le cycle repasse par le début, le numéro du tour suivant est indiqué.
- Si le personnage au premier plan n'a pas de rôle dans ce plan, le bandeau le dit, sans changer de tour.

### Suivi des tours

- Le suivi se fonde sur l'option de Dofus qui donne le focus à la fenêtre du personnage dont c'est le tour (`autoFocusApp` dans les réglages de chaque compte, activée sur les comptes de l'utilisateur au 2026-12-21). C'est ainsi que l'utilisateur joue : en combat, il laisse le jeu passer les fenêtres au premier plan et n'utilise pas les raccourcis de DTM (confirmé le 2026-12-22). L'onglet rappelle l'option dans une aide.
- **Règle** : quand une fenêtre Dofus passe au premier plan et que son personnage tient un rôle « à moi » du plan en cours :
  - au premier focus du combat, le tour est 1 ;
  - si ce rôle est **avant** le dernier rôle détecté dans l'ordre de jeu, un tour est passé : tour + 1 ;
  - s'il est **le même** que le dernier rôle détecté, un tour n'est passé que si une **autre fenêtre Dofus** a eu le premier plan entre-temps. Revenir sur le Sram après un passage sur Discord ne change rien. _(choix du concepteur)_
  - au tour 1, un rôle dont la fenêtre n'est encore jamais passée devant ne peut pas faire avancer le tour : la fenêtre d'avant servait au placement ;
  - après ▶, le focus suivant ne compte pas ce tour une seconde fois ; ◀ annule un ▶ (et inversement), comme si on n'avait rien touché ;
  - sinon on reste au même tour ;
  - le rôle devient le rôle qui joue.
- Quand il ne reste qu'un seul de mes personnages en vie, sa fenêtre garde le premier plan d'un tour à l'autre et Windows ne signale rien : il faut passer le tour avec ▶.
- Les changements de fenêtre **faits par DTM lui-même** (raccourcis fenêtre suivante / précédente, clic sur un pseudo du bandeau des comptes) ne comptent pas : ce sont des consultations, pas des débuts de tour. Sans gêne pour l'utilisateur, qui ne s'en sert pas en combat. _(choix du concepteur)_
- **Raccourcis optionnels** « Tour précédent » et « Tour suivant », dans l'onglet des raccourcis comme « combat terminé » du PL, **sans touche par défaut**. Ils marchent même quand le jeu a le focus. _(demande de l'utilisateur)_
- Un focus sur autre chose (Discord, une fenêtre Dofus sans rôle) ne change rien.
- **Limite connue** : si l'utilisateur affiche lui-même une fenêtre d'un personnage déjà passé (clic dans la barre des tâches), le tour avance à tort. ◀ ▶ corrigent en un clic. Une case « Suivi automatique des tours » permet de passer en tout manuel : le bandeau suit alors le personnage au premier plan, mais seul ▶ change de tour.
- **Limite connue** : si la fenêtre du premier à jouer est déjà passée devant pendant le placement, puis celle d'un personnage qui joue après lui, rien ne distingue ce placement d'un vrai tour et le bandeau affiche « Tour 2 ». ◀ corrige, ou ↺ une fois le combat commencé.
- Un personnage mort ou absent ne gêne pas : le cycle est repéré par l'ordre, pas par la présence de tous.

### Partage

- **Code** : une ligne `DTM-PLAN1:` suivie du plan compressé puis encodé en base64 (alphabet sûr pour les URL). Le plan partagé contient : version du format, nom, rôles (classe, nom du personnage) dans l'ordre, tours (actions par rôle, consignes). Les noms partent avec le plan, puisque le coéquipier en a besoin pour s'y retrouver et que « à lui » s'en déduit. Les liens manuels (rôle relié à la main) ne partent pas. Pour un futur partage public, une option « sans les noms » pourra être ajoutée.
- **Fichier** : le même contenu en JSON lisible, extension `.dtmplan`. Utile quand le code dépasse la limite d'un message Discord (2 000 caractères) : DTM le signale après la copie si c'est le cas. _(choix du concepteur)_
- **Import** : coller un code ou choisir un fichier, puis un aperçu (nom, rôles, nombre de tours) et « Ajouter ». Un plan importé est **toujours ajouté**, jamais écrasé ; si le nom existe, il devient « Nom (2) ». « À moi » s'y déduit des noms comme partout.
- Un code d'une version de format inconnue, abîmé ou trop gros (limite fixée par le concepteur) est refusé avec un message clair. Tout texte importé est affiché comme du texte, jamais interprété comme du HTML.

### Stockage

- Les plans dans `combat-plans.json`, à côté de `config.json`. Le combat en cours (plan, tour, rôle qui joue, dernier rôle détecté, coches, suivi automatique) dans `combat-session.json`, enregistré à chaque changement : il survit à une fermeture. Un fichier abîmé est mis de côté (`.bad.json`) et l'application repart d'un état vide, comme pour `pl-session.json`.
- Les réglages d'affichage du bandeau combat (position, taille) sont gardés comme ceux des autres bandeaux.

## Ce qui est laissé au réalisateur

- Le découpage du code, en suivant le projet : logique pure et testée côté Rust (`combat.rs` : règle de suivi des tours, lecture des notes, format du code), stockage à part (`combat_store.rs`), commandes et événements (`combat-changed`) comme pour le PL.
- La façon de reconnaître les changements de fenêtre faits par DTM lui-même.
- La compression utilisée pour le code et la taille maximale acceptée à l'import.
- La mise en page exacte, dans le style des thèmes existants, d'après la maquette.
- La liste exacte des abréviations de classes acceptées à l'import.
