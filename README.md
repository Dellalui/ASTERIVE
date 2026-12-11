# ASTERIVE ENGINE

**Moteur graphique 3D natif, modulaire et multiplateforme, écrit en Rust.**

> Statut : initialisation documentaire. Aucun moteur exécutable ni résultat de benchmark n'est encore disponible.

Asterive est un nouveau projet indépendant de Brume. Son premier objectif est de construire un socle de rendu temps réel fiable et configurable, avant d'ajouter progressivement les fonctionnalités d'un moteur de jeu généraliste.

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
| Windows x86-64 | P0 | À implémenter |
| Linux x86-64 | P0 | À implémenter |
| Android ARM64 | P1 | Architecture à préparer ; portage après le socle PC |
| macOS / autres | P2 | À évaluer, sans engagement |

Rust est retenu. La pile graphique et les versions de dépendances seront validées à l'étape A00. La piste privilégiée est `wgpu` + `winit`, avec interface légère (par exemple `egui`) ; Bevy reste une alternative à comparer. Aucun backend, GPU ou appareil n'est encore certifié.

## Documentation

- [Vision et périmètre](VISION.md)
- [Architecture et décisions à valider](ARCHITECTURE.md)
- [Roadmap progressive](ROADMAP.md)
- [Stratégie de test et de mesure](docs/TESTS.md)
- [Audit initial](AUDIT.md)
- [Instructions de développement et prompt de projet](AGENTS.md)
- [Journal des changements](CHANGELOG.md)

## Démarrage

Le dépôt contient actuellement uniquement la documentation et les règles de travail. Le premier développement Rust devra fournir un `Cargo.toml`, un `Cargo.lock` et un exécutable documenté. Après cette étape, les commandes de référence seront :

```sh
cargo build --release
cargo run --release
cargo test --workspace
```

Ces commandes ne sont pas encore exécutables dans ce dépôt initial. La CI documentaire, elle, est préparée.

## Contribution et distribution

Voir [AGENTS.md](AGENTS.md) avant toute intervention. Les modifications doivent être ciblées, testées et documentées. Aucune licence publique de redistribution n'a encore été choisie : ne pas considérer Asterive comme open source tant que cette décision n'est pas prise. Les ressources et dépendances ajoutées doivent faire l'objet d'un contrôle de licence.
