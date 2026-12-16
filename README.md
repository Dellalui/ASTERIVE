# ASTERIVE ENGINE

**Moteur graphique 3D natif, modulaire et multiplateforme, écrit en Rust.**

> Statut : V0.1.0-dev, première interface native. Première vue 3D interactive. Le rendu de maillages génériques, les projets et les mesures moteur restent EN DEV.

Asterive est un nouveau projet indépendant de Brume. Son premier objectif est de construire un socle de rendu temps réel fiable et configurable, avant d'ajouter progressivement les fonctionnalités d'un moteur de jeu généraliste.

## Monde 3D

Le cube mesure 1 m de côté et son centre est à l’origine. La grille de référence passe par son centre et reste derrière le cube. Le pas initial vaut 1 m. La molette fait varier la distance et le pas suit par puissances de dix. Les axes X, Y, Z sont respectivement rouge, vert et bleu. Le repère affiche les coordonnées de la caméra en mètres.

| Geste dans la vue | Action |
|---|---|
| Clic droit maintenu + souris | Regarder autour de soi en perspective |
| Clic droit + ZQSD ou WASD | Avancer, reculer et se déplacer latéralement |
| Clic droit + E ou C, Maj | Monter ou descendre selon la caméra, accélérer avec Maj |
| Alt + bouton gauche | Orbiter autour du pivot en perspective |
| Bouton du milieu | Déplacer le cadre |
| Molette | Zoomer ou dézoomer |
| F | Revenir au cadrage initial de la vue |

Les onglets Perspective, Dessus, Face et Droite montrent le même monde. Les trois derniers utilisent une projection orthographique. Fermer avec × et rouvrir avec +. Une vue reste toujours ouverte. Les cadrages sont conservés jusqu’à la fermeture de l’application. La grille se masque depuis les réglages. Le bandeau principal ne reçoit toujours aucun panneau.

## Interface actuelle

L'Éditeur est un atelier permanent : la scène reste au centre pendant les diagnostics. À gauche, la hiérarchie et les calques partagent un groupe d'onglets ; l'explorateur de fichiers est en dessous. À droite, Propriétés et Aperçu 3D ; en bas, Console, Debug, Performances et Stress. Chaque outil peut être fermé, regroupé ou déplacé vers six zones d'ancrage, détaché dans une fenêtre flottante ou une fenêtre native indépendante. Les onglets se déplacent par glisser-déposer : déposer sur la moitié gauche ou droite d'un onglet pour réordonner, ou utiliser la poignée `::` pour déplacer un groupe entier. Cinq larges bandes bleues apparaissent aux bords de la scène pendant le glissement, y compris pour les zones vides ; chaque colonne accepte deux groupes superposés. Sous la scène, déposer à gauche ou à droite pour partager le bandeau inférieur. Un groupe seul prend toute la largeur. Le bandeau supérieur est réservé aux commandes et raccourcis. Y relâcher un panneau annule le déplacement. Un onglet déplacé est ramené automatiquement dans la partie visible de sa barre ; le dépôt central détache un panneau individuel. Une fenêtre flottante interne peut également être ré-ancrée par sa poignée. Le choix de la zone se fait par glisser-déposer. Un clic droit sur un onglet permet de détacher, replier ou fermer le panneau. Les fenêtres détachées proposent directement le retour à l’ancrage et le changement de type de fenêtre. Le filtre Fenêtres peut verrouiller le glissement et le redimensionnement. Un groupe replié se développe temporairement au clic et se referme au clic extérieur ou avec Échap ; il peut être ré-épinglé. La disposition est sauvegardée dans `asterive-settings.layout` (ancrages, visibilité, onglets actifs, repli et tailles des zones), séparément des préférences `asterive-settings.ui`. La position exacte des fenêtres détachées n'est pas persistée dans cette première version. Sous 1240 × 700 points logiques, les outils s'ouvrent à la demande sans écraser la scène ni modifier la disposition large. Les fenêtres natives indépendantes restent à valider sur matériel et gestionnaires de fenêtres réels.

Le bandeau conserve Éditeur, Apprendre (Guide et Exemples) et Diagnostic (accès aux quatre panneaux), avec menus déroulants animés sur 60 ms. L'engrenage ouvre une boîte modale fixe et centrée avec trois onglets : Interface, Éditeur et Aide. Le panneau Aperçu 3D règle la vue de travail, indépendamment de la future configuration du jeu exporté. Le filtre Fenêtres contrôle les neuf panneaux et rétablit la disposition. Les couleurs, dégradés, ombres et poignées discrètes sont conservés. Le catalogue illustré reste exclusif à Apprendre > Exemples.

Les fonctionnalités non implémentées portent **EN DEV** en rouge : renderer 3D, gestion réelle des projets, fichiers, scène et réglages graphiques. Les trois schémas interactifs (projection d'un cube, incidence lumineuse, halo) sont pédagogiques. Les diagnostics réels et les exemples d'erreurs sont séparés. Préférences opérationnelles : thème, échelle, grille, console, aide, appliquer/annuler/défaut/enregistrer, plein écran depuis Vue. Export local des diagnostics et cinq charges de stress CPU combinant transitions d'état et de disposition. Aucun FPS, temps GPU, RAM ou VRAM du moteur n'est simulé.

## Objectif de la première version

Une application native qui ouvre une scène 3D simple et permet de modifier les paramètres graphiques, de déplacer une caméra et de mesurer les performances. Pas de gameplay, de monde procédural ni de simulation astronomique à ce stade.

| Domaine | Premier périmètre |
|---|---|
| Fenêtre | Résolution, redimensionnement, plein écran, VSync, limite FPS |
| Rendu | Géométrie simple, profondeur, textures, lumière directionnelle |
| Caméra | Navigation libre, sensibilité, vitesse, champ de vision |
| Paramètres | Menu, profils, appliquer, annuler, réinitialiser, enregistrer |
| Diagnostics | Temps d'image réels, FPS, percentiles, ressources disponibles |
| Tests | Scène déterministe, validation de rendu, changements répétés de réglages |

## Plateformes

| Cible | Priorité | État |
|---|---|---|
| Windows x86-64 | P0 | Interface à compiler et tester |
| Linux x86-64 | P0 | Interface à compiler et tester |
| Android ARM64 | P1 | Architecture à préparer ; portage après le socle PC |
| macOS / autres | P2 | À évaluer, sans engagement |

Rust est retenu. Ce jalon utilise egui/eframe 0.33.3, wgpu 27.0.1 et winit via eframe pour la fenêtre et le dessin de l'interface. La décision sur le pipeline 3D reste à prendre ; le noyau d'état n'a pas de dépendance graphique. Aucun GPU ou appareil n'est encore certifié.

## Documentation

- [Vision et périmètre](VISION.md)
- [Architecture et décisions à valider](ARCHITECTURE.md)
- [Roadmap progressive](ROADMAP.md)
- [Stratégie de test et de mesure](docs/TESTS.md)
- [Audit initial](AUDIT.md)
- [Instructions de développement et prompt de projet](AGENTS.md)
- [Journal des changements](CHANGELOG.md)

## Démarrage

Le bandeau Asterive est actif par défaut. Sous Windows, l’interface demande par défaut une présentation sans synchronisation verticale pour limiter les saccades lors du déplacement. Des déchirures d’image sont possibles. Linux conserve la synchronisation par défaut. Utiliser `cargo run --release -- --vsync` ou `cargo run --release -- --no-vsync` pour choisir le mode demandé au pilote. La dernière option prévaut. La barre de titre personnalisée contient réduire, agrandir/restaurer et fermer. La zone libre de cette barre déplace la fenêtre ; un double-clic agrandit ou restaure. Trois espaces organisent le bandeau : Éditeur (accès direct), Apprendre (Guide et Exemples), Diagnostic (Debug et Performances). Les menus déroulants se déploient en 60 ms avec un glissement de trois points ; les sous-pages liées sont accessibles directement. Réglages et Fenêtres utilisent des icônes seules avec infobulles ; Fenêtres est un filtre à cases à cocher, indépendant de Vue. Les outils restent en haut à droite, sans panneau de préférences dupliqué. Les zones de travail disposent de fonds distincts, d'un éclairage directionnel doux, de groupes de données en retrait et d'ombres 2D ; les poignées de redimensionnement se signalent au survol. Les sous-menus changent avec l'espace actif. Les rangées de navigation réservent une hauteur bornée pour préserver l'espace de travail, y compris avec un zoom d'interface différent. En cas de problème de déplacement ou redimensionnement avec le gestionnaire de fenêtres, lancer `cargo run --release -- --native-titlebar` pour retrouver les décorations système.

Installer Rust stable (au minimum Rust 1.88), puis ouvrir un terminal à la racine du dépôt. Sous Windows, utiliser la chaîne MSVC avec les outils de compilation Visual Studio.

Pour mettre à jour un ancien lanceur, fermer sa console et exécuter `git pull --ff-only origin main` depuis un terminal dans le dépôt sur main. Le nouveau lanceur s’exécute depuis une copie temporaire pour que Git puisse remplacer le fichier original en cours de route. Les changements du lanceur prennent effet au prochain démarrage.

Sous Windows, un seul lancement par dossier est accepté pendant la mise à jour, la compilation et l’exécution. Le binaire limite les instances partageant le même dossier temporaire Windows. Les fichiers de verrouillage peuvent rester après fermeture, seuls les verrous ouverts comptent. Cargo exécute une seule commande avec deux tâches de compilation au maximum. Sa sortie et celle du moteur sont enregistrées dans `asterive-launch.log`, remplacé au lancement suivant. Ce journal local peut contenir des chemins personnels.

Sous Windows, double-cliquer sur `LANCER.cmd` à la racine du dépôt : il sélectionne main, effectue un pull fast-forward uniquement, puis compile et lance ASTERIVE en Release. En cas d'échec, il affiche l'étape, le code de retour et le dossier courant, puis conserve la console ouverte. Les chemins et versions de Git et Cargo sont affichés. Git doit être disponible dans PATH ; Cargo est également recherché dans le dossier utilisateur. Aucun reset forcé. Si la compilation ou le lancement échoue, le lanceur recherche les événements Code Integrity liés au projet depuis le début de la compilation (3033/3077), affiche les fichiers bloqués et la liste des politiques avec `CiTool.exe -lp` si disponible. Une stratégie Windows peut bloquer les exécutables générés par Cargo (erreur 4551) ; réinstaller Rust ne résout pas ce cas. Le diagnostic ne modifie aucune politique et ne nécessite pas d'élévation automatique. Si la lecture est refusée, consulter le journal CodeIntegrity/Operational et faire vérifier la politique par son administrateur.

**Erreur 4551 / Smart App Control :** `DEBLOQUER.cmd` affiche les politiques Windows en lecture seule, explique la marche à suivre et ouvre Sécurité Windows après confirmation. Le GUID `0283ac0f-fff1-49ae-ada1-8a933130cad6` identifie Smart App Control activé. Windows ne propose pas d'exception individuelle : désactiver cette protection sur un PC personnel est une décision manuelle, globale et potentiellement difficile à inverser selon la version de Windows. Ne pas modifier un poste administré sans accord. Conserver Defender et les autres protections ; relancer `LANCER.cmd` après correction. [Documentation Microsoft](https://support.microsoft.com/fr-fr/windows/security/threat-malware-protection/smart-app-control-frequently-asked-questions).

```sh
cargo build --release
cargo run --release
cargo test --all-targets
```

Le premier build résout les dépendances et génère Cargo.lock ; le verrou doit être enregistré après résolution vérifiée. Le test natif automatisé utilise `cargo run --release -- --smoke-ui` et écrit ses captures dans test-output/ui-smoke/. Les préférences sont enregistrées localement dans asterive-settings.ui, à la racine de lancement.

[Guide de l'interface](docs/INTERFACE.md) · [Décision de pile UI](docs/decisions/0001-interface.md).

## Contribution et distribution

Voir [AGENTS.md](AGENTS.md) avant toute intervention. Les modifications doivent être ciblées, testées et documentées. Aucune licence publique de redistribution n'a encore été choisie : ne pas considérer Asterive comme open source tant que cette décision n'est pas prise. Les ressources et dépendances ajoutées doivent faire l'objet d'un contrôle de licence.

Le lanceur recherche également Cargo dans le dossier utilisateur standard et propose, avec confirmation, l'installation de Rust et des outils MSVC via Winget si absents. Une connexion Internet et éventuellement une élévation de privilèges sont nécessaires.
