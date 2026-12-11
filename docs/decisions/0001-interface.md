# ADR 0001 — Coquille native avant le renderer

Date : 11 décembre 2026. Décision de prototype prise dans le périmètre délégué : construire les menus avant la scène 3D.

Options : wgpu+winit+egui intégrés manuellement (contrôle élevé, coût initial de gestion GPU/événements), eframe+egui sur wgpu (fenêtre et interface immédiatement disponibles, intégration renderer 3D à décider), Bevy (outillage moteur, mais architecture imposée plus large). Retenu : eframe 0.33.3 (MIT/Apache-2.0) et wgpu 27.0.1 (MIT/Apache-2.0), Rust 1.88 minimum, fonctionnalités Vulkan/DX12 explicites et X11/Wayland pour le bureau. Versions directes épinglées ; transitives à verrouiller après résolution. Références API : https://docs.rs/eframe/0.33.3/eframe/trait.App.html et https://docs.rs/eframe/0.33.3/eframe/struct.NativeOptions.html.

Ce n'est pas le choix définitif du renderer 3D. Le noyau d'état est indépendant, l'UI n'importe pas Bevy et ne prétend pas disposer d'un moteur de scène. Une future intégration par texture de rendu ou callback GPU fera l'objet d'une décision A00/A01 distincte. Android n'est ni compilé ni certifié. Pas de licence du dépôt décidée par cette ADR ; les dépendances devront être auditées avant distribution.
