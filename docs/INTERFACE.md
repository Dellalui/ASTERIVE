# Interface Asterive — atelier permanent

## Navigation

| Espace | Disponible | EN DEV |
|---|---|---|
| Éditeur | Scène vierge, grille 2D et panneaux ancrables | Scène, projets, exécution, caméra et transformations 3D |
| Apprendre > Guide | Fiches explicatives et liens vers exemples | Documentation liée aux objets et passes réels |
| Apprendre > Exemples | Catalogue, rotation d'un cube projeté, Lambert, halo | Rendu 3D de chaque exemple |
| Diagnostic | Ouvre les outils Console, Debug, Performances et Tests de stress dans l'Éditeur | Debug visuel 3D, mesures GPU et stress 3D |
| Réglages | Échelle, thème, grille, console, aide et préférences | Réglages applicatifs futurs |
| Panneau Aperçu 3D | Catégories des paramètres graphiques | Renderer et paramètres réels |

L'éditeur reste visible pendant les diagnostics et réglages du moteur. Les fonctions non réalisées portent EN DEV en rouge, sans faux objets ni mesures inventées. Apprendre conserve son espace ; les préférences générales s'affichent au-dessus de la vue courante.

## Disposition par défaut

- Gauche haute : Hiérarchie (onglet Objets) et Calques.
- Gauche basse : Fichiers du projet, catégories Scènes, Code Rust, Shaders WGSL, Textures, Modèles, Ressources. Ce sont des catégories prévues, pas des fichiers existants.
- Centre : scène vierge et grille 2D.
- Droite : Propriétés et Aperçu 3D.
- Bas, sous la scène : Console, Debug, Performances et Stress.
- Haut : disponible comme zone d'ancrage supplémentaire.

L'inspecteur conserve ses champs indicatifs nom, type, calque, transformations, visibilité, matériau et composants. Les catégories du moteur restent des sections EN DEV.

## Déplacer, détacher et restaurer

Glisser un onglet vers un groupe existant pour l'y ajouter ; déposer sur la moitié gauche/droite d'un autre onglet pour l'insérer avant/après. La poignée `::` déplace tout le groupe vers un ancrage et conserve son onglet actif. Cinq larges bandes bleues apparaissent le long des bords de la scène pour choisir les ancrages, y compris vides ; déposer sur le bandeau supérieur ou inférieur pendant le geste choisit aussi le haut ou le bas. Après le dépôt, l'onglet actif est ramené dans la partie visible de sa barre ; l'aperçu reproduit les dimensions du dépôt et le trait bleu indique l'insertion. Déposer au centre détache un panneau individuel dans une fenêtre flottante interne. Le dépôt d'un groupe hors zone est annulé. Échap annule le geste.

Le menu ... de chaque groupe et le clic droit sur un onglet proposent les cinq ancrages, Fenêtre flottante, Fenêtre indépendante, Replier le groupe et Fermer le panneau. Une fenêtre indépendante utilise le gestionnaire de fenêtres du système et peut être déplacée sur un autre écran ; le support et le comportement de la plateforme restent à vérifier. Le backend embarqué revient à une fenêtre interne. Les fenêtres flottantes internes disposent d'une poignée Glisser, ainsi que de Ré-ancrer et Options. Le retour par glissement entre fenêtres natives n'est pas implémenté.

Glisser sur les limites entre panneaux redimensionne les zones, avec poignée visible au survol. Cliquer sur un onglet d'un groupe replié le développe temporairement ; cliquer hors du groupe ou appuyer sur Échap le replie à nouveau. Épingler / développer le maintient ouvert. Le filtre Fenêtres (entonnoir) permet de masquer/réafficher indépendamment chacun des neuf outils, de verrouiller les gestes de déplacement/redimensionnement, ou de rétablir la disposition initiale.

La disposition est enregistrée automatiquement dans `asterive-settings.layout` après interaction : ancrages, derniers ancrages, groupes actifs, visibilité, repli, ordre des onglets et tailles des zones. La version 1 est lue, la version 2 ajoute l'ordre. La position et la taille exactes des fenêtres détachées ne sont pas encore persistées. En cas de fichier invalide, les valeurs par défaut sont restaurées et un diagnostic est émis. Le format des préférences `asterive-settings.ui` reste compatible. Sous 1240 × 700 points logiques, un panneau flottant est ouvert à la demande sans modifier la disposition large.

## Diagnostics et préférences

Console : journal réel et exemples explicitement identifiés, filtres, explications, contrôle local, effacement et export local. Un diagnostic pédagogique n'augmente pas le compteur d'erreurs réelles. Debug : outils de debug visuel prévus, encore EN DEV. Performances : adaptateur wgpu effectivement détecté et catégories de métriques indisponibles. Stress : cinq charges de transitions d'état et de disposition exécutées sur CPU dans un état isolé, sans toucher au projet ni à la vraie disposition. Le test ne mesure ni FPS ni GPU.

Les commandes de préférences modifient un brouillon ; appliquer le rend effectif, annuler revient à l'effectif, défaut prépare les valeurs initiales et enregistrer persiste l'effectif. La préférence Console dans l'éditeur et la visibilité du panneau Console sont synchronisées. Les préférences complètes sont dans la modale Réglages ; l'engrenage ne change pas de page et ne duplique pas les paramètres du renderer. Le panneau Aperçu 3D est accessible depuis l'onglet Aperçu 3D, le filtre et Scène > Réglages de l’aperçu 3D.

Le catalogue illustré appartient uniquement à Exemples : panneau gauche redimensionnable à partir de 1000 points logiques, sélecteur compact en dessous. Le Guide contient des liens vers ce catalogue.

## Fenêtre, style et menus

La fenêtre démarre sans les décorations système. Les commandes réduire, agrandir/restaurer et fermer sont en haut à droite. Glisser sur la zone libre du titre déplace la fenêtre ; double-clic agrandit/restaure, les huit bords/coins redimensionnent. Vue contient le plein écran et la grille de l'Éditeur. Le mode de secours est `cargo run --release -- --native-titlebar`. Le snap Windows et les compositeurs Linux restent à vérifier.

Le titre conserve 54 points et la ligne contextuelle/utilitaire 32 points ; sous 1200 points disponibles, la navigation se replie sur une ligne supplémentaire. Les menus principaux conservent leur déploiement vertical de 60 ms, glissement de trois points, fondu et rotation de flèche. Fermeture immédiate, entrée inactive durant le mouvement, filtre maintenu ouvert pendant les choix. Les menus propres aux docks utilisent les menus natifs d'egui. Le logo bleu provient de la maquette approuvée le 11 décembre 2026 (bitmap 64 × 64 transparent, `assets/branding/asterive.png`). Les nuances de surface, dégradés directionnels, ombre intérieure du viewport et contours discrets restent inchangés. Aucun effet de rendu 3D n'est simulé.

### Fenêtre des préférences générales

Cliquer sur l'engrenage ouvre un dialogue fixe au milieu de l'application, au-dessus de l'éditeur ou de l'espace pédagogique courant. La scène et les panneaux restent en place, le fond est légèrement assombri et ses contrôles ne sont pas actionnables pendant l'ouverture. La modale ne se déplace pas par glissement et s'adapte aux dimensions disponibles ; le contenu peut défiler. Appliquer garde le dialogue ouvert, Annuler restaure le brouillon, Défaut prépare les valeurs initiales et Enregistrer persiste les valeurs appliquées. Fermer, ×, Échap ou clic extérieur ferment en abandonnant seulement les modifications non appliquées. Le lien Réglages de l’aperçu 3D dans l'onglet Éditeur ferme la modale et ouvre le panneau Aperçu 3D, qui reste ancrable. Les préférences ne sont ni un dock ni une fenêtre système indépendante.

### Onglets et portée des réglages

Interface regroupe le thème et l'échelle ; Éditeur regroupe la grille, la console et le lien vers l'aperçu 3D ; Aide contient l'aide contextuelle. Les trois onglets partagent un même brouillon et une rangée d'actions communes. L'ouverture sélectionne Interface. Les réglages de l'aperçu concernent seulement la vue de travail (caméra, résolution, qualité, environnement, optimisation) ; ils restent EN DEV. Les paramètres du projet et profils de rendu du jeu exporté seront séparés à leur implémentation. L'intitulé n'implique aucun changement du rendu final. Les onglets de dock sélectionnés utilisent un texte plus clair en thème sombre.
