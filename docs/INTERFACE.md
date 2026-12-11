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

### Espaces sans doublons

L'Éditeur n'a plus de panneau de catalogue ou de réglages permanent. Projet est un menu de la barre d'outils et la grille reste une commande de vue. Les trois docks contextuels sont la hiérarchie/calques à gauche, l'inspecteur à droite et les fichiers du projet en bas. Le journal succinct optionnel n'affiche que le dernier événement réel et renvoie vers Debug. Le réglage existant console commande ce journal ; Debug reste accessible même si ce réglage est désactivé.

Le catalogue illustré appartient uniquement à Exemples. À partir de 1000 points logiques, il est dans un panneau gauche redimensionnable ; en dessous, un sélecteur compact le remplace. Apprendre contient les fiches et des liens ouvrant Exemples, pas un deuxième laboratoire. Debug contient la console complète, les filtres et les explications. Performances contient les cinq charges de stress ; l'exemple Stress renvoie vers cet espace. Réglages est l'unique propriétaire des préférences générales et des paramètres moteur, avec deux colonnes au-delà de 850 points disponibles et une colonne en dessous.

Le style bleu/cyan, le logo et les textes EN DEV sont conservés. Le renderer 3D reste indisponible.

### Panneaux contextuels

Le menu Panneaux de l'atelier permet de masquer/réafficher indépendamment chaque dock ou rétablir la disposition. À partir de 1240 × 700 points logiques, les trois panneaux sont visibles par défaut et redimensionnables. En dessous, des boutons ouvrent un seul panneau flottant à la fois, fermable et redimensionnable. Les choix sont conservés pendant la session ; les préférences persistées ne changent pas. Les autres espaces n'affichent aucun de ces docks.

La hiérarchie prévoit les objets, caméras, lumières et groupes ; les calques permettront de contrôler visibilité et verrouillage. L'inspecteur présente les futures lignes nom, type, calque, transformations, visibilité, matériau et composants, avec des valeurs absentes tant qu'aucun modèle de scène n'existe. L'explorateur annonce les catégories de fichiers (scènes, code Rust, shaders WGSL et ressources), sans inventer des chemins ou lire des fichiers hors projet. Toutes ces fonctions de scène/projet restent EN DEV ; seul le comportement des panneaux est implémenté.

### Identité visuelle

Le logo `assets/branding/asterive.png` provient de la maquette d'interface Asterive approuvée le 11 décembre 2026. Le symbole A bleu avec arc orbital a été extrait de l'image générée dans la conversation, le fond sombre rendu transparent et les couleurs quantifiées. L'image de 64 × 64 est réutilisée dans l'en-tête et l'icône de fenêtre. Ce petit bitmap reprend le logo de référence, avec les limites de résolution de l'image source ; une version vectorielle haute définition pourra être créée ultérieurement si nécessaire.
