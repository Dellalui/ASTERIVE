# Interface initiale Asterive

## Navigation

| Espace | Disponible | EN DEV |
|---|---|---|
| Éditeur | Vue vide, grille 2D, navigation | Scène, projets, exécution, caméra et transformations 3D |
| Exemples | Catalogue, rotation d'un cube projeté, Lambert, halo | Rendu de chaque exemple en 3D |
| Apprendre | Fiches explicatives et liens vers exemples | Documentation liée aux objets et passes réels |
| Debug | Contrôle des préférences, journal, filtres, explication, export, démonstration d'erreur | Debug visuel 3D et analyse shaders |
| Performances | Adaptateur réellement détecté, stress de transitions CPU | FPS moteur, timings GPU, RAM/VRAM, draw calls et stress 3D |
| Réglages | Échelle, thème, grille, console, aide, plein écran et préférences | Réglages du renderer 3D |

Tout élément moteur non disponible est signalé par EN DEV rouge. Les valeurs d'interface sont distinctes des réglages moteur. Les commandes de préférences modifient un brouillon ; appliquer le rend effectif, annuler revient à l'effectif, défaut prépare les valeurs initiales et enregistrer persiste l'effectif. La grille de l'atelier agit immédiatement sur la grille 2D. Un fichier invalide déclenche un diagnostic et restaure des valeurs sûres. Aucun diagnostic pédagogique n'augmente le compteur d'erreurs réelles. Le plein écran agit sur la fenêtre native ; les fonctions graphiques non réalisées ne disposent pas de faux curseurs.

Le panneau gauche apparaît à partir de 1000 points de largeur logique et le panneau droit à partir de 1240 points, sauf dans la page Réglages où il serait redondant. Les six espaces restent accessibles depuis la navigation. Les panneaux sont redimensionnables, et la console se compacte à petite largeur. Le style bleu/cyan, la typographie de 15 points pour le texte courant, les onglets illustrés et les cartes sont centralisés dans `src/ui/theme.rs`. Les états EN DEV restent visibles et les commandes indisponibles ne peuvent pas être exécutées. Les vignettes sont des schémas pédagogiques ou des symboles ; aucun paysage ni aucune statistique fictive n'est affiché.

### Identité visuelle

Le logo `assets/branding/asterive.png` provient de la maquette d'interface Asterive approuvée le 11 décembre 2026. Le symbole A bleu avec arc orbital a été extrait de l'image générée dans la conversation, le fond sombre rendu transparent et les couleurs quantifiées. L'image de 64 × 64 est réutilisée dans l'en-tête et l'icône de fenêtre. Ce petit bitmap reprend le logo de référence, avec les limites de résolution de l'image source ; une version vectorielle haute définition pourra être créée ultérieurement si nécessaire.
