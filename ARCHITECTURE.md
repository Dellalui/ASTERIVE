# Architecture proposée

Statut : architecture 3D proposée ; première interface native implémentée, décision UI provisoire documentée. Le choix du pipeline 3D complet reste à valider.

## 1. Choix de pile

| Piste | Avantage | Coût / risque |
|---|---|---|
| Rust + wgpu + winit | Contrôle du pipeline, API portable, architecture indépendante d'un moteur de jeu complet | Plus de travail sur la scène, les ressources et les outils |
| Rust + Bevy | ECS, scène, rendu, interface et intégration déjà disponibles | Dépendance à ses conventions et évolutions ; moins de contrôle direct |
| API natives par plateforme | Contrôle maximal | Duplication, complexité et coût de maintenance trop élevés au démarrage |

Recommandation provisoire : wgpu + winit pour un moteur graphique indépendant. Comparer un petit prototype et vérifier les versions, plateformes, capacités GPU et licences actuelles avant de figer les dépendances. Une interface légère, par exemple egui, est candidate ; ne pas ajouter de couche sans utilité démontrée.

## 2. Organisation logique cible

Commencer par un seul paquet Cargo avec des modules. Créer un workspace uniquement lorsqu'une séparation apporte un bénéfice réel (noyau sans GPU, bibliothèque réutilisée, launcher distinct).

```text
src/
  main.rs             # Lanceur de référence
  lib.rs              # Interfaces communes
  core/               # Temps, types, mathématiques, cycle de vie
  rendering/          # Device, surface, pipelines, passes, ressources
  scene/              # Géométrie et transformations
  camera/             # Projection, mouvement, entrées abstraites
  materials/          # Matériaux, textures
  lighting/           # Lumières simples
  settings/           # Configuration, validation, persistance
  diagnostics/        # Mesures et rapports
  platform/           # Fenêtre, clavier, souris, tactile, cycle de vie
  ui/                 # Menu de réglages, indépendant du renderer
shaders/
assets/
examples/
tests/
benchmarks/
docs/
.github/workflows/
```

La V0.1.0-dev crée seulement main.rs, lib.rs, catalog.rs, model.rs, settings.rs et ui/. Le noyau ne dépend pas d'egui ni de wgpu. La fonctionnalité Cargo desktop isole eframe/wgpu. La fenêtre appelle le noyau, et les diagrammes pédagogiques restent dans ui/diagrams.rs. Le renderer 3D est absent ; ne créer que les modules utiles à l'étape active.

## 3. Paramètres

Une configuration typée est l'unique source de vérité. Distinguer réglages demandés, réglages effectifs et capacités détectées. Les réglages non supportés sont désactivés ou refusés avec motif, jamais silencieusement simulés. Les valeurs sont validées avant application, et enregistrées localement dans un format versionné. Les réglages incompatibles peuvent demander une reconstruction de surface ou un redémarrage explicite ; l'échec conserve la configuration précédente.

| Catégorie | Initial | Évolution |
|---|---|---|
| Affichage | Résolution, mode fenêtre, VSync, limite FPS | Échelle de rendu, HDR si disponible |
| Caméra | FOV, sensibilité, vitesse, lissage | Commandes tactiles, manette |
| Qualité | Filtrage texture, MSAA si supporté | Ombres, bloom, post-traitement, LOD |
| Diagnostic | HUD activable, export JSON | Temps GPU, VRAM, captures et traces |

Prévoir profils Bas, Moyen, Élevé et Personnalisé. Aucun profil ne doit afficher un réglage décoratif qui n'a aucun effet. Les réglages encore indisponibles restent dans la roadmap et peuvent être représentés dans les menus comme entrées inactives marquées EN DEV en rouge, sans valeur effective fictive.

## 4. Boucle et ressources

- Temps réel mesuré séparément du temps de simulation ; ne pas simuler un nombre fixe d'images par seconde pour le HUD.
- Entrées normalisées indépendantes du framerate, déplacement stable, comportement défini en cas de perte de focus.
- Rendu et mise à jour distincts, synchronisation claire des tâches, files bornées. Pas de blocage CPU/GPU volontaire à chaque image.
- Ressources réutilisables, durée de vie explicite, reconstruction limitée aux changements réellement nécessaires.
- Gestion de redimensionnement, minimisation, perte de surface/device et restauration ; pas de panic évitable lors d'un événement système normal.
- Logique locale et données sans dépendance au GPU si possible. Coordonnées et référentiels doivent pouvoir évoluer sans imposer des planètes au socle.

## 5. Portabilité

La couche plateforme isole les événements de fenêtre et d'entrée ; le renderer vérifie les fonctionnalités et limites du GPU, sans supposer un backend unique. Windows et Linux sont les premières cibles testées. Android nécessite une intégration native, une gestion du cycle de vie, des entrées tactiles et des budgets thermiques/mémoire spécifiques. Aucune prise en charge Android n'est acquise par la seule utilisation de Rust.

## 6. Décisions A00

Documenter sous `docs/decisions/` la pile choisie, les versions compatibles, le contrat de rendu, les cibles matérielles et les compromis de licence. Les décisions importantes et difficiles à inverser exigent validation. Ne pas surarchitecturer le projet avant le premier rendu.

### Présentation de l'interface

`src/ui/theme.rs` centralise palette, typographie, boutons, cartes, vignettes et logo. La texture du logo est créée une fois par instance de l'interface et réutilisée ; la même image intégrée sert d'icône de fenêtre. La présentation est séparée des données d'état. Aucun changement de pile graphique, de dépendance ou de format de préférences.

### Espaces spécialisés

La navigation sélectionne un espace propriétaire des outils : Éditeur (vue de scène, menu Projet et journal succinct optionnel), Exemples (catalogue latéral ou sélecteur compact), Apprendre (fiches et liens vers Exemples), Debug (console filtrable, détails et export), Performances (stress et mesures), Réglages (préférences et paramètres moteur). Aucun panneau de réglages global n'est monté en dehors de Réglages ; aucun catalogue latéral hors Exemples. L'état et la persistance restent partagés, sans duplication de contrôles ni nouveau format de données.

### Panneaux de l'Éditeur

`src/ui/editor_panels.rs` possède les trois docks contextuels : organisation de scène (hiérarchie et calques), inspecteur et explorateur de fichiers. Visibilité indépendante en mode large (1240 × 700 points logiques minimum), un panneau flottant à la fois en mode compact. Les choix de disposition vivent uniquement pendant la session. Aucun modèle de scène, projet, calque ou fichier fictif ; la grille d'inspection est indicative, sans valeurs éditables. Les fichiers de code Rust futurs pourront contenir des modules, structs, enums et traits ; aucun langage de scripting ou éditeur de code n'est choisi à ce stade. Le catalogue et les réglages globaux restent dans leurs propres espaces.

### Barre de fenêtre et navigation

`src/ui/window_chrome.rs` centralise les commandes de fenêtre desktop : minimiser, maximiser/restaurer, fermer, déplacement et redimensionnement sur huit bords. Le mode par défaut désactive les décorations natives et délègue les opérations au système via ViewportCommand. Aucun calcul manuel de position ni dépendance native additionnelle. Le mode `--native-titlebar` restaure les décorations natives et désactive les commandes et poignées personnalisées. La navigation regroupe les cinq pages de travail en trois espaces et place Réglages dans la zone utilitaire en haut à droite. Les sous-menus sont des actions contextuelles, non des nouveaux espaces ni des graphes de programmation. Les panneaux de scène et les préférences restent inchangés.

La navigation réserve explicitement une rangée horizontale de hauteur finie avant de créer les deux zones gauche/droite. En mode compact, les outils utilisent une rangée de hauteur bornée et les onglets s'enroulent si nécessaire. Les rectangles réels du bandeau et de l'espace central sont exposés aux tests de disposition ; les flèches des menus sont tracées par le painter plutôt que par un glyphe de police. La marge horizontale de l'en-tête passe de 12 à 20 points pour éviter une marque trop près du bord de la fenêtre.

### Menus déroulants et filtres de l'éditeur

Le titre réserve une ligne de 54 points et expose une zone de navigation séparée de ses cibles de déplacement et des commandes système. Les menus textuels se placent dans cette zone dès 1200 points disponibles ; en dessous ils se replient dans une ligne horizontale enroulable. Une seule rangée contextuelle de 32 points contient les actions à gauche et Vue, le filtre et l'engrenage à droite. Les icônes sans texte ont des noms de widget et des infobulles ; leurs rectangles effectivement alloués font partie des contrôles de disposition. Les panneaux sont distingués par les surfaces Dock, Header, Journal et Status de theme.rs, sans bordure ni marge externe. Les séparateurs automatiques des panneaux principaux sont désactivés avec show_separator_line(false) ; egui continue de signaler la poignée au survol et au déplacement. Les contrôles actifs, le cadre des popups et les véritables schémas gardent leurs repères.

`src/ui/theme.rs` centralise les commandes légères, l'espacement des entrées, les groupes et le cadre des menus. `egui::Popup` reste propriétaire de leur ouverture, de la fermeture et du placement. Le temps d'animation egui est fixé à 0,06 seconde : le fondu natif de l'Area fournit aussi la progression du déploiement vertical du popup, la flèche interpole sa rotation, et les repaint sont demandés uniquement pendant les transitions. Les menus se ferment immédiatement ; aucune action différée ni boucle permanente n'est créée. Ce réglage temporel partagé concerne aussi les autres animations natives egui. Aucun effet GPU supplémentaire ni dépendance.

Le filtre maintient le popup ouvert lors des changements et peut masquer indépendamment hiérarchie et calques dans leur dock partagé, inspecteur, fichiers et journal. Le journal conserve la préférence existante ; les sections des docks sont des états de session indépendants pour les dispositions large et compacte. Aucun nouveau format de données.

### Relief des surfaces de travail

Les trois docks possèdent chacun une surface dédiée (Elements, Properties, Files), en clair et sombre, plutôt que réutiliser la même couleur Dock. Le viewport possède un ombrage intérieur de 26 points : un mesh de quatre bandes à alpha décroissant (16 sommets, 8 triangles), peint après la grille et avant le message de scène. Il reste dans le viewport pour ne pas disparaître sous les panneaux opaques. Le message et les popups utilisent les ombres douces d'egui. Aucun post-traitement GPU ni boucle d'animation supplémentaire. Les docks imposent la largeur/hauteur disponible à leur contenu afin que les états vides n'annulent pas la taille obtenue par glissement.

### Éclairage des surfaces et niveaux de contenu

Les trois docks et le bandeau utilisent un dégradé opaque à six sommets et quatre triangles, clair en haut à gauche, plus sombre vers le bas. `theme::lit_surface` réserve une forme de fond avant les widgets et la renseigne après mesure du rectangle réellement occupé ; aucun changement de layout ni de clip des widgets. Les panneaux conservent leurs couleurs de base au bas du dégradé. Les groupes de données utilisent un fond translucide en retrait sans trait ; les catégories de fichiers sont des tuiles statiques légèrement surélevées, pas des boutons fonctionnels. Les titres sont ramenés à 18 points et les états EN DEV sont conservés. Le coût géométrique des quatre grands dégradés est de 24 sommets et 16 triangles ; aucun shader personnalisé, texture, pass de flou supplémentaire ou repaint continu. Le renderer 3D est inchangé.

### Déploiement vertical des menus

Le popup egui conserve sa taille finale, son placement natif et ses comportements de fermeture. `theme::reveal_popup` agit après le rendu du popup sur sa seule couche graphique : rectangle de clipping passant de zéro à la hauteur finale, translation verticale de trois points vers zéro, fondu natif conservé. Le bord d'ancrage s'inverse si le popup doit s'ouvrir vers le haut. Toute la couche est concernée (fond, ombre, contenu). Aucun découpage de la scène, redimensionnement de l'interface ni nouveau système de placement. Pendant la transition, les entrées sont désactivées, car leur rectangle d'interaction reste à sa position finale. Une fois la transition terminée, la couche et les interactions sont celles d'egui sans transformation. La fermeture est immédiate ; pas de popup fantôme ni de capture d'entrée en dehors de son cycle natif. Aucun état de projet, nouveau paramètre ou nouvelle dépendance.

### Navigation groupée

`model::Workspace` partitionne les cinq pages de travail existantes en Éditeur (accès direct), Apprendre (Guide, Exemples) et Diagnostic (Debug, Performances). Réglages reste un accès utilitaire distinct. Les pages, leurs états, les six valeurs de Page et les parcours de stress sont conservés. Le groupe actif est dérivé de la page, sans état redondant. Les onglets contextuels permettent de passer directement entre les deux sous-pages d'un groupe ; les outils propres à chaque page gardent leur portée. Les anciens raccourcis vers les démonstrations et filtres de console sont regroupés dans le catalogue et la console existants ; le lien pédagogique du stress est placé auprès de son test. Les menus utilisent une cible de 26 points et les entrées interactives une hauteur minimale de 24 points, avec marges réduites. La durée native partagée egui est de 60 ms, le glissement de trois points ; les garde-fous du reveal et la fermeture immédiate restent inchangés.

## Architecture active : gestionnaire de panneaux ancrables

Cette section remplace la disposition fixe et les anciennes pages de diagnostic décrites dans les étapes historiques précédentes. `src/ui/dock_layout.rs` contient neuf identifiants stables de panneau, six zones (deux par colonne et deux sous la scène), une place unique par panneau (ancré, flottant, natif ou fermé), le dernier ancrage et les onglets actifs. Les placements et tailles appartiennent à un modèle versionné ; aucun panneau ne possède une deuxième instance d'état métier. Le calcul de rectangles réserve la scène centrale, borne les tailles selon l'espace disponible et évite les recouvrements entre zones. En mode compact (<1240 × 700 points logiques), une sélection flottante de session est indépendante de la configuration large. Les groupes repliés peuvent s'ouvrir temporairement au clic, puis se fermer à l'extérieur ou par Échap ; un groupe épinglé reste développé.

`src/ui/dock_view.rs` réutilise les corps de panneaux existants, qu'ils soient dans une zone, une fenêtre egui ou un viewport natif immédiat. Les onglets ont des cibles de drag distinctes de la fenêtre système, un aperçu d'ancrage, un menu d'options accessible au clic droit ou via ... et des poignées de taille visibles uniquement en interaction. Le déplacement dans une zone vide est possible près des bords ; le dépôt au centre détache en fenêtre egui. Les fenêtres détachées reviennent à un ancrage par leur barre de commandes. Les viewports natifs indépendants utilisent `show_viewport_immediate` : choix volontairement simple pour partager l'état de Shell sans verrou ni deuxième modèle. Limites : repaint couplé des viewports immédiats, comportement Wayland/Windows et multi-écran à vérifier sur matériel, position exacte des fenêtres détachées non persistée ; pas de fractionnement arbitraire récursif ni de glisser-déposer natif entre fenêtres système. Les cadres flottants internes sont le fallback sur backend embarqué. Aucun ajout de dépendance.

`asterive-settings.layout` (version=1) enregistre automatiquement, après interaction, les placements, derniers ancrages, onglets actifs, repli et tailles des zones ; parsing borné et validé, remplacement via fichier temporaire, restauration sûre en cas d'erreur. `asterive-settings.ui` conserve le format précédent ; l'option console et sa visibilité restent synchronisées. Les anciennes valeurs Page::Debug et Page::Performance sont conservées pour les liens et le stress mais routées vers les panneaux dans l'Éditeur. L'espace Apprendre garde sa propre vue ; les préférences générales utilisent désormais une modale indépendante de la navigation. Le panneau Moteur réutilise les réglages EN DEV de l'ancien écran Réglages. Le stress CPU combine désormais les cinq charges existantes de transitions d'état avec le même nombre de transitions d'ancrage isolées, sans modifier la vraie disposition. Les coûts CPU/GPU et la stabilité multi-fenêtres réels restent non mesurés.

### Préférences générales en modale

`Shell::settings_open` est indépendant de `State::page`. L'engrenage ouvre une `egui::Modal` dans le viewport racine, ancrée au centre et non déplaçable. La vue courante et les panneaux sont dessinés comme auparavant, puis la modale au premier plan avec un fond légèrement assombri qui bloque les clics. La largeur est bornée à 460 points de contenu, avec marges et défilement vertical si nécessaire ; aucun viewport natif supplémentaire ni état de disposition. Le raccourci historique Page::Settings route vers l'Éditeur et ouvre la modale pour compatibilité. Fermer, Échap ou clic extérieur annulent uniquement le brouillon non appliqué ; Appliquer garde la modale ouverte, Enregistrer conserve la persistance existante. Le lien Moteur ferme la modale puis ouvre son panneau. Les commandes des viewports outils natifs sont désactivées tant que la modale est ouverte ; les décorations système restent gérées par l'OS. Le glissement de docks et le redimensionnement personnalisé ne s'exécutent pas derrière la modale. Aucune dépendance ni changement de format.

### Onglets de préférences et séparation du rendu exporté

`SettingsTab` sélectionne Interface (échelle, thème), Éditeur (grille, console, accès à l'aperçu 3D) ou Aide (aide contextuelle). Le corps défilant réserve une hauteur bornée et les actions Appliquer/Annuler/Défaut/Enregistrer restent communes : une seule structure de brouillon, aucun changement de format ni perte d'édition au changement d'onglet. La modale reste fixe, ouvre sur Interface et garde ses règles de fermeture. L'identifiant stable Dock::Engine est conservé pour la compatibilité des dispositions, mais ses libellés deviennent Aperçu 3D de l'éditeur. Les réglages graphiques et environnementaux encore EN DEV décrivent uniquement la vue de travail ; profils de rendu du jeu et export seront configurés séparément lors de leur implémentation. Aucun comportement de renderer n'est ajouté. Texte d'onglet sélectionné des docks éclairci en thème sombre pour améliorer le contraste.

### Glisser-déposer des outils

Le modèle conserve les cinq ancrages existants et ajoute un ordre global des neuf identifiants, utilisé pour retrouver l'ordre relatif des onglets. La disposition v2 contient une permutation validée ; v1 reste lisible avec l'ordre historique. DragSource distingue panneau et groupe ; le dépôt d'un groupe sur un autre fusionne les onglets dans leur ordre, sans duplication et avec conservation du panneau actif. Le dépôt d'un groupe hors ancrage est annulé ; un panneau individuel peut être détaché. Les six cibles de dépôt sont superposées à la scène uniquement pendant le geste ; la prévisualisation est calculée à partir d'une copie du modèle après dépôt. L'état de glissement, verrouillage des gestes et rectangles des onglets ne sont pas persistés. Pas de nouveau renderer ni de dépendance. Les divisions récursives libres, le focus maximisé et les profils multiples nécessitent un chantier distinct ; le glissement inter-fenêtres natives reste à vérifier sur matériel.

Les six cibles de dépôt utilisent des bandes disjointes sur les bords de la scène, plutôt que des petits rectangles. La disposition v3 conserve les indices des anciennes versions. L’ancien groupe haut (3) devient droite basse, le bas (4) devient bas gauche. Bas droite (5) conserve sa largeur et les deux groupes partagent la hauteur. Le bandeau supérieur refuse tout dépôt. Les versions 1 et 2 restent lisibles.

## Vue centrale 3D

Voir [la décision de rendu](docs/decisions/first-world.md). `src/ui/camera.rs` calcule le repère, `world.rs` gère les entrées et les onglets, `gpu.rs` prépare le pipeline et `world.wgsl` dessine la scène.
