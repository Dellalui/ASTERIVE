# Tests, stress et performances

Statut : première CI Rust et tests de l'interface écrits ; leurs résultats doivent être vérifiés. Le moteur 3D et les tests Android restent à réaliser.

## Tests adaptés à chaque changement

- Unitaires : types de réglage, limites, erreurs, mathématiques, temps, transitions d'état.
- Intégration : création/libération de ressources, resize, changement de profil, chargement de configuration invalide, retour aux valeurs sûres.
- Graphiques : scènes déterministes, captures et assertions sur le résultat rendu. Utiliser une tolérance documentée selon GPU/pilote plutôt qu'une égalité pixel naïve.
- Plateformes : Windows et Linux ; Android dès le portage, notamment suspension/reprise, tactile et perte de surface.
- Non-régression : reproduire un bug avant correction quand possible ; ne pas désactiver ou affaiblir un test pour obtenir du vert.

## Scène permanente de stress

Une scène de diagnostic indépendante doit proposer cinq charges : normale, représentative, élevée, extrême, saturation volontaire. Les nombres exacts d'entités et effets sont à définir selon la fonctionnalité, et doivent rester configurables et reproductibles. Chaque nouveau système graphique rejoint cette scène s'il est pertinent. Prévoir activation/désactivation, graine fixe, répétition, remise à zéro, export. Ne pas charger la scène de stress au démarrage normal.

Les tests longs alternent déplacement, redimensionnement, changements de paramètres, création/libération d'objets, pauses et reprises. Mesurer la mémoire après échauffement, vérifier les ressources résidentes et l'absence de dégradation progressive. Tester en release ; garder les tests longs séparés de la CI rapide.

## Mesures

Mesurer les intervalles réels entre images et distinguer cadence CPU, cadence de rendu et présentation effective si disponible. Rapporter FPS moyens, 1 % et 0,1 % low (avec formule et méthode), médiane et p95/p99 des temps d'image, temps max, dépassements des budgets. Compléter selon disponibilité par temps CPU/GPU, RAM processus, VRAM, draw calls, triangles, ressources et temps de chargement.

Toute comparaison avant/après utilise même machine, GPU/pilote, résolution, réglages effectifs, scénario, graine, échauffement et durée ; répéter les mesures. Les compteurs de géométrie ne sont pas des mesures de RAM/VRAM. Ne pas annoncer 60 FPS ou une mémoire inférieure à 2 Gio sans mesure. Les machines CI non contrôlées ne doivent pas imposer de seuil absolu FPS arbitraire.

## Exports et CI

Exports JSON versionnés : version du moteur/commit, plateforme, GPU/pilote si connu, configuration effective, scénario, graine, durée, métriques, unités et données indisponibles explicitement nulles. Utiliser des fixtures indépendantes du backend pour les invariants. CI : formatage, lint, compilation, tests rapides ; workflows séparés pour GPU, compatibilité, stress et mesures longues. Les captures logicielles ne remplacent pas un test sur GPU réel.

## V0.1.0-dev — interface

- `cargo test --release --no-default-features --lib` : noyau sans GPU (9 tests), bornes, fichiers de préférences, navigation, erreurs pédagogiques et stress.
- `cargo test --release --all-targets` : ajoute le rendu egui headless de toutes les pages et exemples aux tailles 1440×900 et 800×640. Ne certifie pas l'apparence pixel à pixel.
- `cargo run --release -- --smoke-ui` : démarre une vraie fenêtre wgpu, parcourt six pages et les trois schémas, reçoit huit captures GPU, vérifie taille et présence de rouge, écrit les images PPM dans test-output/ui-smoke/. Timeout explicite ; pas d'écriture des préférences utilisateur. CI Linux sous Xvfb et Vulkan logiciel. Ne remplace pas une recette visuelle humaine ni un test GPU matériel.
- Stress interface : 10 / 100 / 1000 / 10000 / 50000 transitions déterministes (navigation, exemples, préférences et journal borné à 64 événements), exécution isolée. La durée affichée est un temps CPU d'état, jamais un FPS. La scène de stress 3D reste EN DEV.
- Recette manuelle : redimensionner, ouvrir toutes les pages, changer les trois démonstrations, vérifier les mentions EN DEV, filtrer un diagnostic pédagogique, exporter, appliquer/annuler/rétablir et enregistrer les préférences, relancer et tester le plein écran. Vérifier la lisibilité à petite taille et DPI élevé.

### Compatibilité compilateur

Le noyau et le binaire utilisent deny(future_incompatible) pour transformer les avertissements d'incompatibilité future du code Asterive en erreurs. Les tests existants et le contrôle rustfmt restent actifs. Ne pas contourner ces contrôles par allow ou suppression de tests.

### Contrôle de l'harmonisation visuelle

Les tests du thème contrôlent le décodage et la transparence du logo, la présence du bleu, le respect du thème clair/sombre et la taille minimale du texte et des commandes. Le test headless parcourt les mêmes pages et exemples aux tailles précédentes, plus un thème clair et une configuration à 125 %. Le smoke natif conserve les huit vues historiques et ajoute les captures settings-light et editor-compact (125 % et fenêtre 960 × 720 demandée). Chaque image doit contenir au moins 40 pixels rouges des indicateurs de développement et 70 pixels bleus dans la zone de marque en haut à gauche ; ces seuils sont des contrôles de présence, pas une comparaison pixel à pixel ni une certification de fidélité à la maquette. Les dix captures PPM sont exportées comme artefact CI.

### Non-régression des espaces

Le test workspace_controls_do_not_leak_into_other_pages fait rendre chaque page à 1440 × 900 et 800 × 640, puis inspecte les formes de texte réellement peintes : une seule zone de préférences dans Réglages, catalogue uniquement dans Exemples en disposition large, laboratoire uniquement dans Exemples, journal succinct uniquement dans Éditeur, console complète uniquement dans Debug, stress uniquement dans Performances. Les dix captures natives, tests du noyau, du thème et de navigation existants restent actifs. Recette : changer de page à plusieurs largeurs, ouvrir Projet, masquer/réactiver le journal, filtrer Debug, sélectionner un exemple et accéder au stress depuis son lien. Aucun changement de scénario GPU 3D.

### Panneaux de l'Éditeur

Deux tests d'état vérifient les trois visibilités indépendantes, le panneau compact unique et les seuils de disposition. Le test de rendu `editor_docks_hide_reopen_and_compact_inspector_renders` vérifie le masquage et la réapparition de chaque dock, le rendu du panneau flottant et sa disparition lors d'un changement d'espace. Le test d'isolation existant vérifie aussi les quatre titres de panneaux. Les dix captures historiques restent actives ; `editor-compact-properties` ajoute une onzième capture. Recette : redimensionner les docks, masquer/rétablir chacun via Panneaux, réduire la fenêtre et ouvrir/fermer les panneaux à la demande, changer d'espace. Vérifier les états vides EN DEV et l'absence de faux fichiers ou propriétés modifiables. Pas de mesure renderer 3D.

### Barre de titre personnalisée

Trois tests de `window_chrome` contrôlent les commandes selon l'état maximisé/plein écran, la détection des huit bords et les clics simulés sur les trois boutons natifs (vérification de la commande de viewport effectivement émise). Le test d'isolation des espaces vérifie aussi les sous-menus propriétaires. Les 11 captures de fenêtre et les tests précédents restent actifs. Recette manuelle Windows/Linux : réduire/restaurer depuis la barre des tâches, agrandir/restaurer et double-cliquer sur le titre, déplacer, redimensionner par chaque bord et coin, basculer le plein écran, fermer, tester le mode --native-titlebar, vérifier les sous-menus à diverses tailles et échelles. Tester le snap sous Windows et au moins un compositeur Linux ; la CI sans gestionnaire de fenêtres ne certifie pas ces opérations natives.

### Régression du bandeau trop haut

`header_reserves_only_its_rows_across_sizes_and_pages` parcourt six configurations (1920×1080, 1440×900, 1150×760, 800×640, 960×720 à 125 %, 1650×896 à 90 %) et les six pages, après stabilisation de quatre frames. Il contrôle les rectangles réels des panneaux, limite le bandeau à 205 points en large ou 250 en compact, exige un espace de travail d'au moins 100 points et 22 % de la hauteur logique, et vérifie que les libellés de navigation et de scène sont effectivement dans leur rectangle de clipping. Le smoke applique les mêmes assertions géométriques avant chacune des 11 captures ; la simple présence de formes ou de marqueurs rouges n'est plus suffisante. Les deux tests d'isolation/masquage précédemment échoués restent actifs. Recette Windows : démarrage, agrandir/restaurer, zoom 90/100/125 %, menus et visibilité des docks.

### Navigation déroulante et filtres

`filters_independently_control_hierarchy_and_layers` contrôle les deux sections, le dock partagé et l'indépendance des modes large/compact. `dropdowns_navigate_and_filter_the_actual_editor` produit des frames egui et des événements souris sur les cinq menus, choisit leurs entrées, vérifie la navigation effective et l'absence de commande native StartDrag, puis masque/rétablit la hiérarchie, conserve les calques, masque le journal et ouvre Réglages. Le test d'isolation en 800 × 640 reste identique pour la présence du stress ; son interface est remontée avant les mesures non implémentées. Tous les contrôles géométriques et les 11 captures précédents sont conservés. Recette : vérifier le bandeau large/compact, les flèches et icônes sans glyphes manquants, les cinq filtres à la souris, le clavier, le thème clair/sombre et la disposition à 90/100/125 %, puis les commandes système. Aucun résultat de performance du moteur n'est revendiqué.

### Animation et bandeau allégé

Le test `actual_popup_fades_from_transparent_to_opaque_and_restarts` ouvre le vrai popup egui avec une horloge d'entrée contrôlée, mesure son opacité intermédiaire puis finale, vérifie la fermeture et une nouvelle ouverture animée. Le test de navigation clique toujours les cinq menus puis leurs entrées et le filtre ; il utilise désormais les rectangles des deux icônes sans texte, avance les frames durant l'animation et vérifie l'absence de StartDrag lors de l'appui et du relâchement. Les assertions d'isolation et de disposition vérifient la présence du filtre uniquement dans Éditeur, les rectangles non superposés des icônes et le bandeau plus court en mode large. Les limites historiques de hauteur et les onze captures sont conservées. Recette : ouvrir/fermer/réouvrir rapidement les menus, cliquer à l'extérieur et Échap, cocher plusieurs filtres, observer la lisibilité et le fondu en clair/sombre et aux différentes échelles. Les tests de fenêtre logicielle ne constituent pas une mesure de fluidité matérielle.

### Surfaces et poignées discrètes

`workspace_surfaces_have_no_outline_and_distinct_tones` vérifie les quatre surfaces et les deux thèmes. `editor_resize_handle_is_quiet_until_hover_and_remains_draggable` inspecte les traits effectivement peints sur la limite du dock gauche : aucun trait visible au repos, retour du trait et du curseur de redimensionnement au survol, déplacement réel de la poignée par événements souris et géométrie centrale toujours valide. Les onze captures et les tests précédents restent actifs. Recette : vérifier l'absence de traits fixes, le survol et le glissement des limites gauche/droite/basse, le contraste des états vides et menus dans les deux thèmes. Aucune mesure de performance supplémentaire n'est revendiquée.

### Contrôle du relief rendu

Le test des surfaces couvre les sept couleurs des deux thèmes. `inset_shadow_is_a_bounded_gradient_not_a_border` vérifie les quatre bandes, les 16 sommets, les 8 triangles, l'alpha et les limites géométriques, y compris petite surface. `check_editor_depth` vérifie la première capture native sombre : échantillonnage des fonds dans les rectangles réels des trois docks, proximité des couleurs attendues (tolérance 8 par canal), différences minimales de luminosité cumulée et ombre intérieure comparée à une zone sans grille. Le test de glissement qui échouait reste inchangé. Les 11 captures existantes et les tests fonctionnels restent actifs. Recette : vérifier le contraste, les ombres et le redimensionnement de chaque dock sur Windows/Linux, avec les deux thèmes et plusieurs échelles. Les tests ne certifient pas à eux seuls la fidélité esthétique à la maquette.

### Dégradés directionnels

`directional_surface_light_has_six_vertices_and_real_tonal_range` vérifie les quatre surfaces dans les deux thèmes : six sommets, quatre triangles, géométrie bornée, couleurs opaques, progression du haut vers le bas et conservation de la couleur de base. Le contrôle `check_editor_depth` de la capture native échantillonne désormais les marges libres de texte en haut et en bas des trois docks et du bandeau ; le cumul RGB doit différer d'au moins 18. Le contrôle de couleur de base et d'ombre intérieure est conservé. Les tests de clic, d'isolation, de redimensionnement et les onze captures restent actifs. Recette : vérifier la lisibilité et la hiérarchie visuelle, le contraste en clair et sombre, le glissement des docks et les échelles 90/100/125 %. Aucun résultat de performance matérielle n'est revendiqué.

### Animation ascenseur

`elevator_geometry_anchors_both_directions_and_finishes_at_rest` vérifie les cinq phases de progression, le bord fixe et la translation dans les deux sens. `actual_popup_reveals_its_layer_and_blocks_hidden_actions` utilise le vrai popup et l'horloge d'entrée d'egui : inspecte les rectangles de clipping et le texte réellement peint, clique sur une entrée encore masquée, vérifie l'absence d'action, rouvre le menu, contrôle l'augmentation de la hauteur visible, le retour à la position finale et le clic fonctionnel après déploiement. Le test de fondu existant, les interactions de navigation, filtres, tests de dimensionnement et onze captures restent actifs. Recette Windows/Linux : ouvertures successives, changements rapides de menus, Échap/clic extérieur, cases du filtre, plusieurs échelles et thèmes, ouverture vers le haut si l'espace l'impose. La CI ne certifie pas la fluidité matérielle ; aucun FPS ou coût GPU n'est inventé.

### Navigation groupée et animation rapide

`workspaces_partition_all_non_settings_pages` vérifie la partition des cinq pages de travail, sans nouveau format d'état. Le test des menus ouvre les quatre destinations des deux groupes, clique les onglets contextuels et revient directement à Éditeur, puis vérifie comme auparavant les filtres et réglages. Le test de disposition contrôle les trois libellés principaux et la présence exclusive des onglets du groupe actif dans le bandeau. Les tests de fondu et d'ascenseur vérifient les phases intermédiaires, le clic bloqué, la réouverture et la disponibilité finale avec une horloge resserrée (60 ms au lieu de 160). Aucun seuil de clipping ou d'isolation supprimé ; onze captures conservées. Recette : changements rapides de sous-pages, filtre, clavier, différentes échelles et thèmes. La durée est une configuration, non une mesure de latence matérielle.

## Atelier permanent et ancrage (architecture actuelle)

Les recettes historiques portant sur les trois docks fixes, le journal succinct et les pages séparées sont remplacées par les contrôles suivants, sans suppression des contrôles de rendu et de géométrie. Le modèle vérifie la place unique des neuf outils, le regroupement dans les six zones, fermeture/réouverture, round-trip versionné, fichiers invalides et remplacement, sélection compacte indépendante et conservation de la scène aux tailles extrêmes. `exercise_layout` exécute les cinq charges déterministes, vérifie la place unique, les bornes du viewport et la restauration finale ; il est également exécuté par le bouton de stress de l'interface. Les tests egui simulent les clics des menus Diagnostic et Apprendre, les onglets, le filtre, les réglages et l'exécution réelle du stress ; ils vérifient que Debug et Performances restent dans l'Éditeur, sans duplication des commandes. `actual_tabs_drag_group_detach_and_redock` déplace l'explorateur de gauche à droite par des événements souris, le détache puis le ré-ancre. `collapsed_group_opens_temporarily_and_closes_outside` vérifie le repli, et `native_tool_falls_back_to_embedded_and_reanchors` vérifie le fallback en headless. Le test de resize reste un glissement réel et les assertions de pixels du relief utilisent les rectangles réellement dessinés des trois zones. Les onze captures historiques sont conservées, avec les pages Debug/Performance désormais ancrées, et quatre captures supplémentaires : engine-settings, stress-dock, floating-engine, redocked-top (15 au total).

Recette manuelle Windows/Linux indispensable : déplacer les onglets vers chacun des cinq ancrages, déposer au centre, fermer et réouvrir, tester groupes repliés et Échap, redimensionner, détacher en vraie fenêtre système et déplacer vers un deuxième écran, fermer/ré-ancrer, basculer thème/zoom, redémarrer et vérifier la disposition, changer d'espace avec des fenêtres détachées. Tester notamment le retrait d'un écran et les compositeurs Wayland/X11. Le smoke automatique vérifie les fenêtres intégrées, pas le déplacement de véritables fenêtres secondaires. Les positions détachées ne sont pas persistées dans cette version. Les résultats matériels, FPS/RAM/VRAM, fuite et stabilité prolongée multi-fenêtres restent à mesurer.

### Préférences modales

`application_preferences_are_centered_modal_and_keep_workspace` ouvre la modale via le véritable engrenage, contrôle sa géométrie, simule un glissement du titre puis un changement non appliqué, clique sur la navigation derrière le fond modal, vérifie que le clic n'active pas la navigation et que le brouillon est abandonné sans changer la scène ni les docks. `preferences_modal_applies_and_closes_without_leaving_learning` vérifie l'ouverture depuis un exemple, l'application du thème, Échap et la restauration du brouillon, la conservation de l'exemple et l'accès au panneau Moteur. Le smoke vérifie les bornes, le centrage et la présence de l'Éditeur sous les captures settings, settings-light, settings-compact (16 captures en tout). Les tests existants de disposition et d'isolation incluent la route historique Settings. Les préférences et la disposition ne sont pas écrites par le smoke. Recette : thème clair/sombre, zoom, redimensionnement, fermeture extérieure et interactions avec les fenêtres natives détachées.

### Préférences à onglets

`preference_tabs_share_draft_and_keep_dialog_centered` utilise les vrais clics de la modale : modifie le thème dans Interface, passe à Éditeur, vérifie que le thème n'y est pas affiché et que la grille est accessible, modifie la grille, passe à Aide, modifie l'aide et vérifie que les trois valeurs restent dans le brouillon jusqu'à Appliquer. Contrôle du centrage et conservation de la modale. Le test d'ouverture depuis Apprendre passe désormais par Éditeur pour la grille et l'accès à l'aperçu. Le test des docks sélectionne Aperçu 3D, sans modification de l'identifiant Engine. Les 16 captures et les tests existants restent actifs. Recette : vérifier les trois onglets en clair/sombre et au zoom 80–125 %, le contraste du dock actif, le lien vers l'aperçu et les actions communes. Aucun profil de jeu ni rendu 3D n'est simulé.

### Lanceur Windows

Recette à exécuter sous Windows : double-clic depuis un clone à jour puis avec un commit distant disponible ; vérifier lancement Release depuis un chemin avec espaces. Tester Git/Cargo absents, réseau indisponible, divergence Git et erreur de compilation : arrêt avant lancement et console ouverte. Vérifier qu'aucun reset forcé n'est effectué. Recette non exécutée ici.

Vérifier également que chaque échec indique son étape et son code de retour non nul, notamment lorsque Git ou Cargo manque. Recette Windows non exécutée ici.

Recette supplémentaire : Cargo hors PATH mais présent dans .cargo/bin, Rust absent, MSVC absent, refus utilisateur, Winget absent et installation échouée. Vérifier la reprise après installation. Non exécutée sous Windows.

Diagnostic Code Integrity : `powershell -NoProfile -File .\tests\diagnostic-windows.ps1` couvre neuf cas synthétiques (événements 3077/3033 pertinents, exécutable final, autre application/projet, événement ancien, mode audit, autre exécutable, absence d'événements). CI Windows dédiée. Recette réelle : compiler sur le poste bloqué, vérifier l'affichage du 3077 et de la politique, conserver le code Cargo, puis tester une erreur Cargo ordinaire et un journal inaccessible. Aucun changement de sécurité pour provoquer un blocage. Non exécuté localement.

Assistant `DEBLOQUER.cmd` : tests Windows CI du code retour de `--help` (0) et d'un argument inconnu (2), sans ouverture de fenêtre ni changement de politique. Recette manuelle : exécution normale, choix N (aucune ouverture) puis O (ouverture de Sécurité Windows), navigation vers Smart App Control et relance du build après une correction autorisée. Vérifier également l'absence de CiTool. La CI ne désactive pas Smart App Control et ne prouve pas le déblocage du poste utilisateur.

### Glisser-déposer des groupes et ordre des onglets

`reorder_and_group_drop_preserve_order_active_and_legacy_layout` vérifie le changement d'ordre, la fusion de groupes, la sélection active, le rejet d'un ordre dupliqué, le round-trip v2 et la lecture v1. Le test de géométrie existant vérifie les cinq cibles réelles. `actual_drag_reorders_tabs_and_moves_entire_group` et `locked_docking_does_not_move_tabs` simulent des événements souris dans egui, vérifient le dépôt effectif et le verrouillage. Les cinq charges de stress incluent la fusion, le déplacement et le réordonnancement ; elles vérifient l'unicité de la permutation. Les tests UI et les 16 captures existants demeurent. Recette Windows/Linux : déplacer un onglet, un groupe, ré-ancrer une fenêtre flottante, déposer dans une zone vide, annuler avec Échap, verrouiller/déverrouiller, redimensionner, redémarrer et vérifier l'ordre. Le glissement hors fenêtre dépend de la livraison d'événements par le système ; les fenêtres natives disposent toujours des commandes explicites. Non exécuté localement.

### Correction des bords de dépôt

Le test `drag_bands_cover_both_sides_and_bottom` vérifie les six bandes, leur géométrie disjointe, les bords externes du rectangle éditeur et le centre toujours flottant. `actual_drag_reaches_six_bands_and_rejects_header` simule les événements souris depuis un panneau, vers les six ancrages dont les deux zones du bas initialement vides, puis vers le bandeau et le pied de fenêtre. Le bandeau doit annuler le geste sans modifier la disposition. Vérifier la migration v1/v2, le partage des deux colonnes et le retour à pleine largeur sous la scène. Après un dépôt accepté, le panneau déplacé doit être actif après chaque dépôt et rester accessible dans la barre défilante. Les cinq charges de stress vérifient également la géométrie et la destination des six bandes à chaque transition ; les tests précédents et 16 captures sont conservés. Recette Windows/Linux en mode large : répéter sur les bords, zones vides et occupées, et avec une barre d'onglets trop longue. Non exécuté localement.

## Déplacement de la fenêtre principale

Sous Windows et Linux, comparer `cargo run --release` et `cargo run --release -- --native-titlebar` sur le même écran. Répéter dix glissements rapides puis lents par la barre de titre. Distinguer le délai initial des à-coups pendant le trajet. Vérifier le double-clic, les bords, le retour du plein écran et le déplacement indépendant des panneaux. En cas de conflit, `--native-titlebar` est prioritaire. Consigner le système, le compositeur, la fréquence et les saccades observées.

Avec le bandeau Asterive, comparer le lancement normal, `--vsync` et `--no-vsync`. Le lancement normal doit demander le même mode que `--no-vsync` sous Windows et `--vsync` sous Linux. Vérifier les déchirures éventuelles. En présence des deux options, la dernière prévaut. Comparer à taille et fréquence identiques. Le test unitaire contrôle la configuration demandée, sans mesurer la cadence du bureau ni garantir le mode effectif du pilote.

## Actions des onglets

Le test `tab_context_keeps_collapse_without_position_choices` ouvre le menu par clic droit sur Fichiers, vérifie l’absence des destinations et replie le groupe sans déplacer les panneaux. Vérifier également le passage entre fenêtre flottante et indépendante, puis le bouton Ré-ancrer sur Windows et Linux.

## Vue 3D

Le contrôle de la carte « SCÈNE VIERGE » et l’échantillonnage fixe de son fond sont remplacés par la vérification de l’onglet Perspective et de pixels du cube, des deux axes et du fond. Les tests de maillage de l’ombre restent en place. Tester les repères à 10¹² m, la phase fractionnaire, la rotation autour du pivot et autour de l’œil et 10 000 transitions par caméra. Fermer puis rouvrir les vues et vérifier les cadrages.

Sur Windows et Linux, essayer les gestes du README, la perte de focus, un glissement de panneau, le changement de taille, le zoom et la désactivation de la grille. Vérifier le retour par F. Les tests CPU de navigation ne mesurent pas la cadence GPU.

### Régression du gel de la vue

`drag_releases_and_next_frame_accepts_input` enchaîne deux glissements (droit puis milieu), vérifie le changement de pivot et sa stabilité après relâchement. Sur machine réelle, répéter les gestes, puis ouvrir un menu et fermer la fenêtre.

## Démarrage Windows

`tests/launcher.ps1` utilise des substituts Git et Cargo dans un répertoire temporaire, maintient un premier lancement actif, exige le refus du second, vérifie le journal puis le redémarrage. Le test Rust Windows vérifie le partage exclusif et la libération du fichier. La cause exacte des consoles signalées sur le poste utilisateur reste à confirmer.

Le test Windows remplace aussi LANCER.cmd par un script plus court pendant le pull simulé. Il exige une seule exécution de Cargo, aucun passage dans le fichier remplacé et la suppression de la copie temporaire.
