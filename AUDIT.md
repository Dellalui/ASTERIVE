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

## 11 décembre 2026 — harmonisation visuelle

Retour utilisateur : typographie trop petite, disposition trop brute et logo texte différent de la maquette. La CI du commit d7e78c3 a réussi intégralement. Correction : thème partagé bleu/cyan, texte courant 15 points et commandes de hauteur minimale 28 points, onglets illustrés, cartes pour les exemples et paramètres, console à deux zones, scène vide encadrée. Le logo bleu orbital a été extrait du visuel approuvé, détaché du fond sombre et quantifié dans un PNG transparent de 64 × 64 ; cette ressource remplace le A textuel et l'icône générique de la fenêtre. La provenance est documentée. Il ne s'agit pas d'une reconstruction vectorielle pixel parfaite. Les vignettes sont des dessins d'interface. Les fonctions inachevées restent signalées EN DEV et non exécutables. Les préférences, diagnostics et exemples existants sont conservés. Le panneau de réglages latéral disparaît sur sa propre page pour éviter les doublons ; les panneaux sont adaptés à la largeur logique (1000/1240 points). Aucun changement du renderer, des dépendances ou des formats de sauvegarde.

Deux tests supplémentaires (logo décodé, thème et lisibilité) ; test headless existant étendu à quatre configurations ; smoke natif étendu de 8 à 10 vues avec contrôle de la marque bleue dans l'en-tête, captures thème clair et compact. Vérification locale du PNG : SHA Git a96cb6eb202be5747645106a07710302f8268ae6, 735 pixels bleus opaques et 3173 transparents. Pas de compilation Rust locale, pas de mesure FPS/RAM. La nouvelle CI et la recette visuelle utilisateur restent nécessaires ; la maquette comporte un paysage non implémenté et ne doit pas servir de référence de fidélité du renderer à ce stade.

## 11 décembre 2026 — clarification des espaces

Retour utilisateur : les préférences générales du panneau droit répètent Réglages, et le catalogue est affiché partout. Suppression des panneaux latéraux globaux au profit d'espaces spécialisés. Éditeur : scène pleine largeur et menu Projet, grille contextuelle et journal réel compact optionnel. Exemples : catalogue uniquement dans cet espace, sélecteur compact si largeur <1000 points. Debug : console complète, filtres, explications et export. Performances : seul écran d'exécution des charges de stress ; l'exemple Stress y renvoie. Réglages : préférences générales, fenêtre et réglages moteur dans deux colonnes lorsque la largeur le permet. Apprendre conserve les fiches et les liens vers l'espace Exemples. Choix ergonomiques complémentaires : déplacement de Projet dans un menu contextuel pour libérer la scène, réduction du journal éditeur et centralisation du stress. Les fonctionnalités existantes restent accessibles ; mêmes préférences et même logo, aucune dépendance nouvelle. Les états EN DEV sont conservés.

CI du commit e7f1e8f : documentation, formatage et Linux (dont dix captures) réussis au moment du contrôle ; Windows encore en cours. Un test de non-régression est ajouté aux tests existants : inspection du texte effectivement peint à deux tailles, sur les six pages, pour vérifier la présence unique du catalogue, des préférences, de la console et du stress dans leurs espaces respectifs. Pas de compilation locale ni de mesure CPU/GPU pour cette réorganisation ; validation CI et visuelle utilisateur nécessaire.

## 11 décembre 2026 — docks contextuels

Demande : grille de propriétés à droite, calques et fichiers liés au futur projet. Ajout de trois panneaux exclusivement dans Éditeur : hiérarchie/calques à gauche, inspecteur à droite, fichiers en bas. Ils sont masquables et redimensionnables ; menu Panneaux pour rétablir la disposition. Mode compact : fenêtre flottante unique sélectionnable, sans réduire la scène. Les préférences générales et le catalogue ne reviennent pas. États vides et champs indicatifs EN DEV : aucun projet, objet, calque ou fichier n'est inventé ; aucune lecture de disque ou création de classes/scripts. Choix de prototype : seuil 1240 × 700 points logiques, trois docks visibles par défaut sur écran large, disposition non persistée, catégories de fichiers Scènes/Code Rust/Shaders WGSL/Ressources.

CI du commit 1af7360 : documentation, formatage et Linux réussis au contrôle, Windows encore en cours. Trois tests ajoutés (état des docks, seuil adaptatif, rendu et masquage) et test d'isolation des espaces étendu. Smoke natif : une capture de l'inspecteur compact ajoutée aux dix existantes. Pas de compilation locale ni de mesures matérielles ; nouvelle CI à vérifier. Aucune dépendance ni modification des préférences.

## 11 décembre 2026 — barre personnalisée et menus contextuels

Choix validé par l'utilisateur : suppression des décorations système, boutons minimalistes, menus principaux aérés, outils Réglages/Vue/Fenêtres sous les contrôles de fenêtre, sous-menus adaptés à l'espace. Implémentation via les ViewportCommand egui de la version déjà utilisée, sans dépendance supplémentaire. Huit zones de resize de cinq points logiques, désactivées en maximisé/plein écran ; double-clic sur la zone libre et déplacement natif. Mode de secours --native-titlebar. La fermeture suit le cycle normal de la fenêtre. La navigation retire Réglages de la rangée principale au profit d'un seul bouton utilitaire. Les actions Projet/Scène, sélection d'exemples en compact, diagnostic et choix de charge sont déplacées dans les sous-menus propriétaires. Vue contient le plein écran et la grille de l'éditeur ; Fenêtres contrôle ses docks. Pas de deuxième panneau de préférences. Choix de mise en page : menu Fenêtres réservé à l'Éditeur, boutons principaux sans icônes superposées, rangée utilitaire séparée en largeur compacte. Le moteur, les préférences et la disposition des docks ne sont pas modifiés.

CI du commit ae43490 : documentation et Native UI entièrement réussies. Trois tests écrits pour les commandes, les huit bords et les clics simulés ; test d'isolation des espaces renforcé ; 11 captures historiques conservées. Pas de compilation locale ni de manipulation réelle d'un bureau Windows/Linux. Le snap Windows, le double-clic et le comportement de la décoration personnalisée restent à vérifier sur un gestionnaire de fenêtres réel (Xvfb seul n'est pas représentatif). Aucun changement Brume, notifications ou dépendances ; pas de benchmark.

## 11 décembre 2026 — régression de hauteur du bandeau

Capture utilisateur : la barre de titre est visible mais la navigation s'affiche au milieu de l'écran et les panneaux de scène ne sont plus accessibles. La CI e55ca30 confirme deux échecs de tests UI (workspace_controls_do_not_leak_into_other_pages et editor_docks_hide_reopen_and_compact_inspector_renders), après 9 tests de noyau réussis. Cause identifiée : les with_layout horizontaux centrés héritent de toute la hauteur disponible dans le TopBottomPanel, puis avancent le curseur du parent au-delà de la zone normale. Correctif : allocation d'une rangée de 46 points, deux rectangles enfants bornés en largeur/hauteur, disposition compacte avec rangée utilitaire de 44 points et onglets enroulables. Flèches de menus dessinées et marge horizontale agrandie. Aucun changement de fonctionnalité, d'état des préférences ou des commandes système.

Test supplémentaire de géométrie réellement allouée et de texte non rogné sur six configurations (dont 1650 × 896, 90 %), toutes les pages. Le smoke natif vérifie désormais également les hauteurs du bandeau et de l'espace central avant chaque capture. Les tests précédemment échoués sont conservés sans assouplissement fonctionnel. Pas de compilation locale ni de mesure FPS ; CI et recette sur la fenêtre Windows maximisée nécessaires.

## 11 décembre 2026 — menus déroulants et identité affinée

L'utilisateur a validé la maquette à bandeau bleu lumineux, menus textuels, engrenage Réglages et entonnoir Fenêtres. Le bandeau conserve ses hauteurs bornées et les commandes natives. Le logo existant est conservé ; le trait lumineux est une approximation vectorielle légère de la maquette, pas une image de fond ni un effet HDR. Les raccourcis des menus ouvrent les espaces, les trois démonstrations 2D, le guide, les filtres de diagnostic et la fiche de stress. Les sous-menus d'actions restent sur leurs pages. Fenêtres comporte cinq filtres (hiérarchie, calques, inspecteur, fichiers, journal), avec maintien du popup lors de changements et états distincts des sections en compact/large. Choix de mise en page : navigation dans le titre à partir de 1200 points disponibles, sinon rangée enroulable ; icônes dessinées avec des traits pour éviter les polices manquantes. La couleur de fond est légèrement plus profonde, le badge EN DEV reste insécable et passe sous le titre si nécessaire. Pas de nouvelle fonctionnalité 3D.

CI du commit 2743a23 : les 9 tests du noyau et 10 des 11 tests binaires ont réussi sur Windows et Linux, y compris le test de hauteur du bandeau ; un test d'isolation échoue en 800 × 640 sur le titre du stress. Il est conservé : la page Performances place maintenant son contrôle de stress réel avant les métriques moteur indisponibles. Deux tests supplémentaires écrits, portant sur l'indépendance des filtres et les clics réels egui de navigation/filtre/engrenage. Les 11 captures et tous les anciens tests sont conservés. Pas de compilation locale ni de mesures matérielles ; nouvelle CI et fidélité visuelle à vérifier. Aucune modification du moteur, de Brume ou des notifications.

## 11 décembre 2026 — sobriété des menus et animation

Demande utilisateur : éviter le spectaculaire, animer les dropdown de 0 à 100 % et revoir les sous-menus. Choix de présentation : fondu d'ouverture de 160 ms utilisant l'animation temporelle native d'egui, rotation de la flèche, fermeture immédiate, entrées de 29 points minimum et groupes lisibles. Deux lignes en mode large, actions contextuelles et outils sur la même ligne, engrenage et filtre sans libellé visible mais avec infobulles et noms de widgets. Ligne de marque continue, bordures et textes explicatifs répétitifs allégés. L'aide déplacée dans des infobulles n'est pas supprimée. Les commandes et filtres existants, le logo, les préférences et le mode de secours sont conservés. Le temps d'animation partagé d'egui affecte également ses autres transitions natives. Pas de nouvelle dépendance, de changement moteur ni de format de données.

CI du commit 092cc7f : le job Linux a exécuté 9 tests noyau et 13 tests binaires, avec 12 binaires réussis et un échec de hauteur à 1150 × 760 (206 points au lieu du maximum 205) ; formatage en échec. La fusion des rangées corrige la cause présumée, sans augmenter les limites du test. Test ajouté du fondu réel du popup à des temps déterministes, y compris réouverture ; tests de clics adaptés aux rectangles des icônes et attente de l'animation, contrôle de géométrie des icônes et de la hauteur renforcé. Les onze captures existantes et les tests précédents restent actifs. Pas de compilation locale ni de mesures matérielles ; nouvelle CI et validation visuelle nécessaires.

## 11 décembre 2026 — suppression des traits décoratifs

Retour utilisateur : trop de lignes horizontales et verticales autour des panneaux, du bandeau et du journal. Les séparateurs natifs egui sont désormais masqués au repos pour les panneaux de travail (ils restent actifs et visibles au survol ou glissement des poignées). Les fonds définissent les différentes zones, les marges externes et contours superflus sont retirés, les groupes sont espacés au lieu d'être soulignés. L'inspecteur conserve ses colonnes sans rayures ; les contours de la scène et de son état vide sont retirés, le quadrillage 2D reste présent, légèrement atténué. Choix : conserver l'indicateur de menu actif, les contours des menus flottants, boutons et sélections utiles, sans changer les dimensions fonctionnelles des docks ni l'animation de 160 ms. Les thèmes clair et sombre sont conservés.

La CI du commit 8d211d3 a signalé un échec de formatage ; 32 blocs rustfmt ont été repris après vérification exacte du contexte. Les jobs natifs Windows et Linux du commit précédent ont ensuite terminé avec succès (tests et captures du workflow). Deux tests supplémentaires écrits : couleurs et absence de contour des surfaces, puis rendu effectif et glissement de la poignée du dock gauche. Les onze captures, tests de navigation, animation et géométrie restent actifs. Aucune dépendance ni modification du moteur. Pas de compilation locale ni de mesure FPS/RAM ; la nouvelle CI et la recette visuelle Windows/Linux restent nécessaires.

## 11 décembre 2026 — relief réellement visible

Mesure de la capture utilisateur 1910 × 1030 (WEBP) : fond hiérarchie, inspecteur et fichiers identique, RGB approximatif (13,29,44). Le bandeau (19,33,46) et le journal (17,31,42) se distinguaient trop peu. Les trois docks recevaient effectivement la même Surface::Dock et aucune ombre d'interface n'avait été ajoutée au précédent correctif. Nouvelles surfaces sombres : hiérarchie (16,29,41), inspecteur (23,39,53), fichiers (32,50,65), bandeau (26,43,59), journal (14,25,36), état (7,15,23). Palette claire distincte aussi. Choix : profondeur modérée, pas de réintroduction des traits. Ombres intérieures de 26 points dans la scène et ombres douces du message central/popups. Le mesh d'ombre ajoute 16 sommets et 8 triangles UI ; pas de benchmark ni de garantie FPS.

La CI du commit 4442e2a a échoué sur le test de glissement du dock gauche (position 209,8 inchangée malgré un déplacement demandé de 32 points) après 9 tests noyau et 15 tests binaires réussis sous Linux. Cause probable vérifiée dans l'implémentation SidePanel d'egui 0.33.3 : le panneau reprend la largeur réellement occupée par son contenu ; une zone vide peut se rétracter malgré le redimensionnement demandé. Le contenu des docks force désormais sa largeur ou hauteur disponible. Le test de glissement est conservé sans réduction de seuil. Trois blocs rustfmt du commit précédent ont été repris. Ajout d'un test du mesh dégradé et d'assertions sur les pixels de la vraie capture native : distinction des trois fonds et assombrissement près d'un bord. Les 11 captures et tous les autres tests sont conservés. Pas de compilation locale ni de recette de la nouvelle version ; CI nécessaire. Aucun changement de fonctionnalité, de dépendance ou de format de données.

## 11 décembre 2026 — niveaux visuels des surfaces

Capture utilisateur 1441 × 827 : les ombres de scène sont visibles. Échantillons WEBP : hiérarchie (17,29,41), inspecteur (23,39,52), fichiers (32,50,65), bandeau (25,43,60), centre de scène (7,17,27). Les couleurs prévues sont effectivement présentes, mais les grands aplats restent uniformes. Choix : créer du relief dans les surfaces plutôt que renforcer le noir autour de la scène. Dégradé directionnel haut-gauche/bas des trois docks et du bandeau, groupes de données en retrait, tuiles de catégories légèrement surélevées, titres plus compacts. Aucun trait décoratif, effet lumineux spectaculaire, nouveau bouton ou objet fictif. Le clair et le sombre restent disponibles ; les anciennes ombres et animations sont conservées. Les quatre dégradés ajoutent 24 sommets et 16 triangles ; coût réel non mesuré.

Quatre blocs rustfmt du commit précédent ont été repris. Un test du dégradé borné vérifie les sommets, les indices, l'opacité et le contraste ; le contrôle des pixels natifs exige désormais un écart de luminosité entre haut et bas des trois docks et du bandeau, en plus de la distinction des couleurs et de l'ombre déjà contrôlées. Les onze captures, contrôles de géométrie et tests de redimensionnement sont conservés. Aucune compilation locale ni validation matérielle de cette nouvelle version. Aucun changement de dépendance, de fonctionnalité, de format de données ou de dépôt Brume.

## 11 décembre 2026 — correction de compilation E0283

Le build Windows du commit 7605aeb échoue dans theme::lit_surface : Painter::set accepte impl Into<Shape>, mais l'appel .into() sur le Mesh introduit un type intermédiaire non inférable. Passage direct du Mesh, dont la conversion vers Shape est déjà prévue par egui 0.33.3. Aucun changement de comportement ni de rendu, aucune dépendance. Reprise de 6 blocs de formatage issus de la CI après vérification de leur contexte. Les tests de dégradés, de géométrie, de clics et les onze captures existantes restent inchangés ; compilation et tests de cette correction à valider en CI.

## 11 décembre 2026 — effet ascenseur des menus

Demande validée : ajouter un déploiement vertical des dropdowns, avec un léger glissement, plutôt que leur seul fondu. Le helper commun conserve l'animation temporelle egui de 160 ms et applique à la couche du popup une révélation de 0 à 100 % et une translation de huit points. Si la place impose une ouverture vers le haut, le sens s'inverse. Les contenus ne sont pas recalculés à une hauteur variable. Choix : les entrées sont désactivées pendant le déploiement, car leurs zones interactives restent fixes ; la fermeture conserve le comportement immédiat, y compris Échap/clic extérieur, sans animation de fermeture. Le filtre reste ouvert pendant les choix une fois déployé. Ce traitement n'ajoute ni texture, shader, dépendance ni format de données. Le coût réel CPU/GPU n'a pas été mesuré.

CI du commit 2447bfc : jobs natifs Windows/Linux réussis ; Linux a validé 9 tests noyau et 18 tests binaires ainsi que les 11 captures et les assertions de relief. Un bloc de formatage restant a été corrigé sans modifier la logique. Deux tests supplémentaires écrits : ancrage haut/bas et progression de la géométrie, puis contrôle du clipping de la vraie couche peinte, des clics pendant le déploiement, de la réouverture et de l'action après ouverture complète. Le test de fondu et les tests existants sont conservés. Pas de compilation locale (outil Rust indisponible), ni de recette matérielle du nouveau mouvement. Validation du nouveau commit par CI nécessaire.
