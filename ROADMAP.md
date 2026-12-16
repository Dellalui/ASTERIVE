# Roadmap

Première vue 3D intégrée avec caméra libre, vues orthographiques, cube et grille analytique. Reste à valider sur matériel physique et à généraliser aux maillages. Les cases ne sont cochées qu'avec preuves et liens vers les résultats de validation.

| ID | Priorité | Étape | Critère de sortie |
|---|---|---|---|
| A00 | P0 | Choisir et figer la pile Rust | Décision documentée, dépendances vérifiées, environnement de référence |
| A00-UI | P0 | Coquille native et menus V0.1.0-dev | Six espaces, états EN DEV, schémas pédagogiques, préférences et tests de rendu de la fenêtre ; CI initiale réussie |
| A00-UI-VIS | P0 | Harmonisation avec la maquette | Logo, ergonomie, contraste, disposition adaptative, captures et validation utilisateur |
| A00-UI-ORG | P0 | Espaces spécialisés et suppression des doublons | Contrôles propriétaires par page, éditeur dégagé, test de non-régression des textes rendus, recette utilisateur |
| A00-UI-DOCK | P0 | Panneaux contextuels de l'Éditeur | Hiérarchie/calques, inspecteur, fichiers, états vides EN DEV, disposition adaptative et tests ; raccordement aux données de scène/projet dans les jalons suivants |
| A00-UI-CHROME | P0 | Barre de titre personnalisée et menus contextuels | Commandes natives, déplacement, huit bords de resize, fallback, navigation responsive, bornes réelles de hauteur et visibilité du viewport, tests de commandes et recette Windows/Linux |
| A00-UI-MENU | P0 | Navigation légère et filtres | Menus déroulants animés, bandeau sobre, surfaces distinctes, dégradés directionnels et ombres 2D sans traits permanents, deux rangées en mode large, commandes d'affichage, interactions et progression du fondu et du déploiement vertical rapide, navigation groupée vérifiées, recette sur plusieurs tailles |
| A00-UI-DOCK-MANAGER | P0 | Atelier permanent et panneaux ancrables | Explorateur à gauche, neuf outils réutilisables, cinq zones, regroupement, glissement, repli, fenêtres flottantes/native, disposition versionnée, stress et recettes multi-écrans |
| A00-UI-DRAG | P0 | Glisser-déposer des panneaux | Poignées de groupe, ordre persisté, aperçu des cibles, ré-ancrage flottant et verrouillage des gestes ; validation native. Divisions libres, focus et profils multiples à planifier séparément. |
| A00-UI-PREF | P0 | Préférences générales modales | Dialogue centré fixe à onglets, séparation aperçu/rendu exporté, conservation de la vue et des docks, blocage des interactions arrière, tests appliquer/fermer et captures clair/sombre/compact |
| A01 | P0 | Fenêtre native et cycle de vie | Premier rendu, redimensionnement, fermeture, erreurs de surface gérées |
| A02 | P0 | Scène simple et caméra | Triangle puis cube/plan, profondeur, navigation stable et contrôlable |
| A03 | P0 | Paramètres graphiques | Menu réellement fonctionnel, validation, profils et persistance, restauration |
| A04 | P0 | Textures et éclairage de base | Matériaux simples, lumière directionnelle, tests visuels reproductibles |
| A05 | P0 | Diagnostics et scène de stress | Temps d'image, percentiles, mesures avant/après, export JSON, test long |
| A06 | P0 | Distribution Windows/Linux | Compilation release et tests sur les deux plateformes, procédure d'installation |
| A07 | P1 | Android | Prototype ARM64, tactile, reprise/suspension, mesures sur appareil |
| A08 | P1 | Optimisations graphiques | Indexation, instancing, culling, streaming ou LOD selon besoins mesurés |
| A09 | P2 | Rendu avancé | Ombres, post-traitement, HDR/bloom, matériaux avancés, selon validation |

A01–A05 peuvent être découpées en petits commits. Ne pas attendre la fin d'une grosse version pour ajouter les tests. La scène de stress doit être indépendante de la scène standard.

## Portes de validation

- Avant première release : tests rapides, intégration, contrôle de rendu GPU, exécution Windows/Linux, mesures sur matériel réel, documentation et limitations.
- Avant Android : définir un profil mobile, confirmer la pile de packaging, tester suspend/reprise et les erreurs GPU, mesurer batterie, mémoire et température sur appareil.
- Les mondes planétaires, gameplay, réseau et éditeur ne sont pas des objectifs de cette première roadmap. Ils devront faire l'objet d'une décision distincte.
