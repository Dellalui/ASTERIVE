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

Le panneau latéral gauche et les paramètres à droite sont masqués si la largeur logique est inférieure à 930 points ; les six espaces restent accessibles depuis la navigation. Les panneaux peuvent être redimensionnés. Le style suit la direction bleu/cyan de la maquette validée, sans image de fond ni fausses statistiques.
