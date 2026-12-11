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
