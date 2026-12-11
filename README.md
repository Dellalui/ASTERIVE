# ASTERIVE ENGINE

**Moteur graphique 3D natif, modulaire et multiplateforme, écrit en Rust.**

> Statut : V0.1.0-dev, première interface native. Le renderer 3D, les projets et les mesures moteur restent EN DEV.

Asterive est un nouveau projet indépendant de Brume. Son premier objectif est de construire un socle de rendu temps réel fiable et configurable, avant d'ajouter progressivement les fonctionnalités d'un moteur de jeu généraliste.

## Interface actuelle

Le style reprend la maquette approuvée : logo bleu avec arc orbital extrait du visuel d'origine, onglets, cartes illustrées et console structurée. Les vignettes sont des schémas, pas des captures d'un moteur 3D. Panneaux adaptatifs et typographie agrandie pour une meilleure lisibilité. Chaque espace ne contient que ses propres outils : l'Éditeur réserve la place à la scène et à ses panneaux contextuels (hiérarchie, calques, inspecteur de propriétés, fichiers), le catalogue est exclusif à Exemples et les préférences générales sont exclusives à Réglages.

Six espaces en français : Éditeur, Exemples, Apprendre, Debug, Performances et Réglages. La scène est vide ; une grille 2D peut être affichée. Les fonctionnalités non implémentées portent un indicateur rouge **EN DEV** et les commandes moteur ne sont pas actives. Les trois schémas interactifs (projection d'un cube, incidence lumineuse, halo) sont pédagogiques, pas des rendus de scène. Le catalogue prépare aussi terrain/LOD, atmosphère, particules et stress. Les diagnostics réels et les exemples d'erreurs sont séparés.

Préférences opérationnelles : thème clair/sombre, échelle de l'interface, grille, console, aide, appliquer/annuler/défaut/enregistrer, plein écran depuis Vue. Export local des diagnostics, cinq charges de stress de l'état de l'interface. Aucun FPS, temps GPU, RAM ou VRAM du moteur n'est simulé.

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

La barre de titre personnalisée contient réduire, agrandir/restaurer et fermer. La zone libre de cette barre déplace la fenêtre ; un double-clic agrandit ou restaure. Trois espaces organisent le bandeau : Éditeur (accès direct), Apprendre (Guide et Exemples), Diagnostic (Debug et Performances). Les menus déroulants se déploient en 60 ms avec un glissement de trois points ; les sous-pages liées sont accessibles directement. Réglages et Fenêtres utilisent des icônes seules avec infobulles ; Fenêtres est un filtre à cases à cocher, indépendant de Vue. Les outils restent en haut à droite, sans panneau de préférences dupliqué. Les zones de travail disposent de fonds distincts, d'un éclairage directionnel doux, de groupes de données en retrait et d'ombres 2D ; les poignées de redimensionnement se signalent au survol. Les sous-menus changent avec l'espace actif. Les rangées de navigation réservent une hauteur bornée pour préserver l'espace de travail, y compris avec un zoom d'interface différent. En cas de problème de déplacement ou redimensionnement avec le gestionnaire de fenêtres, lancer `cargo run --release -- --native-titlebar` pour retrouver les décorations système.

Installer Rust stable (au minimum Rust 1.88), puis ouvrir un terminal à la racine du dépôt. Sous Windows, utiliser la chaîne MSVC avec les outils de compilation Visual Studio.

```sh
cargo build --release
cargo run --release
cargo test --all-targets
```

Le premier build résout les dépendances et génère Cargo.lock ; le verrou doit être enregistré après résolution vérifiée. Le test natif automatisé utilise `cargo run --release -- --smoke-ui` et écrit ses captures dans test-output/ui-smoke/. Les préférences sont enregistrées localement dans asterive-settings.ui, à la racine de lancement.

[Guide de l'interface](docs/INTERFACE.md) · [Décision de pile UI](docs/decisions/0001-interface.md).

## Contribution et distribution

Voir [AGENTS.md](AGENTS.md) avant toute intervention. Les modifications doivent être ciblées, testées et documentées. Aucune licence publique de redistribution n'a encore été choisie : ne pas considérer Asterive comme open source tant que cette décision n'est pas prise. Les ressources et dépendances ajoutées doivent faire l'objet d'un contrôle de licence.
