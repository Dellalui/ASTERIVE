# Audit initial

Date : 10 décembre 2026. Périmètre : dépôt de démarrage documentaire.

| Élément | État constaté |
|---|---|
| Identité et vision | Documentées |
| Code Rust / Cargo | Non créé |
| Pile graphique | wgpu/winit proposés, décision A00 en attente |
| Paramètres et scène 3D | Spécifiés, non implémentés |
| Tests Rust, GPU et mobiles | Aucun exécuté |
| Performances / RAM / VRAM | Aucune mesure |
| CI | Workflow documentaire préparé ; exécution distante à vérifier après publication |
| Licence | Non choisie |
| Brume | Projet indépendant, aucune modification ni import de code |

## Risques à suivre

- Choisir trop tôt une pile ou un découpage excessif sans prototype.
- Afficher des options sans comportement effectif ou perdre des préférences au redémarrage.
- Confondre FPS moyens et fluidité réelle ; comparer des configurations différentes.
- Introduire des dépendances PC qui bloquent Android sans les isoler.
- Lancer trop tôt la génération procédurale ou les systèmes de jeu avant la validation du rendu de base.

## Prochaine intervention

A00 : comparer et valider la pile, fixer une version Rust et des dépendances compatibles, préciser les appareils de référence. A01 : première fenêtre et premier rendu, avec tests et rapport de validation. Toute décision doit rester traçable.

## 11 décembre 2026 — V0.1.0-dev

Périmètre demandé : interfaces vierges, quelques exemples, indicateurs rouges EN DEV sur toutes les fonctions inachevées. La maquette validée est utilisée comme direction visuelle ; aucun paysage ou chiffre illustratif n'est présenté comme rendu réel. Choix de prototype : eframe/egui 0.33.3 et wgpu 27.0.1 pour la fenêtre, Rust >=1.88, backends Vulkan/DX12, noyau indépendant, trois schémas pédagogiques 2D, sept entrées de catalogue, diagnostic d'exemple explicitement étiqueté. Dépôt public inchangé, intégration initiale dans main par commit non forcé. Aucune modification de Brume ou des notifications.

Fonctionnel au niveau du code : navigation, filtres et explications du journal, préférences d'interface versionnées, plein écran, export texte, cinq charges de stress de l'état. Non implémenté : scène 3D, projets, caméra 3D, moteur graphique et tous ses réglages et mesures. Aucun import de code/ressource Brume. Aucun asset externe.

Tests ajoutés : 9 tests de noyau (3 préférences, 2 catalogue, 4 état) et 1 test de rendu headless parcourant six pages et sept exemples aux deux tailles. Smoke natif : huit captures wgpu et présence de pixels rouges ; mesure de performance non revendiquée. CI Windows/Linux, formatage/lint et captures préparés. Le poste d'exécution de l'intervention n'a ni Cargo ni accès réseau aux distributions Rust : pas de compilation locale ni de mesures matérielles. Cargo.lock non inventé, à générer par Cargo et versionner après résolution vérifiée. Validation réelle de l'interface et compatibilité Android restent ouvertes.

## 11 décembre 2026 — correctif de compatibilité Rust

Compilation release utilisateur réussie, avec 8 avertissements float_literal_f32_fallback. Les 8 épaisseurs de Stroke::new (7 dans diagrams.rs, 1 dans ui/mod.rs) sont explicitement typées f32. Le groupe de lints future_incompatible est désormais refusé dans le binaire et le noyau ; aucune suppression d'avertissement. Les 48 blocs de formatage fournis par rustfmt dans la CI précédente ont été appliqués après vérification exacte du contexte source. Aucun changement fonctionnel ou de dépendance.

CI du commit a105cde : documentation, builds Windows/Linux, tests noyau et UI, lint et smoke graphique logiciel (8 captures) réussis. Échec isolé du contrôle de formatage ; il n'est pas désactivé. Les mêmes tests sont conservés pour le correctif. Aucune compilation locale ni mesure de performances ; validation du nouveau commit par CI nécessaire.
