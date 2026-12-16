# Journal des modifications

## Non publié — mise à jour du lanceur

- Exécution depuis une copie temporaire pour éviter une reprise en milieu de commande si Git remplace LANCER.cmd pendant le lancement.

## Non publié — démarrage Windows

- Protection contre les lancements concurrents du script et du moteur, compilation limitée à deux tâches et journal local de lancement.

## Non publié — interactions 3D

- Suppression des lectures imbriquées du contexte egui pendant les glissements de caméra. Le clic droit ne demande plus de rafraîchissement continu sans focus.

## Non publié — monde 3D

- Cube unité, grille adaptative, caméras f64, navigation libre et quatre vues réouvrables. Le réglage existant de grille pilote le plan 3D.

## Non publié — onglets des panneaux

- Retrait des menus de positionnement et des boutons « … » et « Options ». Les six zones restent accessibles par glisser-déposer.

## Non publié — ancrage des panneaux

- Deux groupes par colonne et deux sous la scène, avec séparateurs réglables. Le bandeau supérieur refuse les panneaux. Les anciens onglets du haut passent en bas de la colonne droite lors de la lecture des dispositions v1 et v2.

## Non publié — fenêtre principale

- Sous Windows, le lancement normal reprend le mode `--no-vsync` validé sur le poste signalé. `--vsync` rétablit le réglage précédent. Linux reste inchangé.

- Retour au bandeau Asterive par défaut. Le passage aux décorations système n’a pas résolu les saccades signalées sous Windows. Ajout de `--no-vsync` pour isoler la présentation GPU.

## Non publié — dépôt sur les bords de l'éditeur

- Cibles de dépôt étendues aux bords de la scène et de la fenêtre, y compris zones haut/bas vides ; onglet déplacé ramené dans la partie visible de sa barre.
- Tests de géométrie et de gestes vers les cinq ancrages.

## Non publié — glisser-déposer des outils

- Ordre des onglets modifiable et sauvegardé (lecture des dispositions v1 conservée), déplacement de groupes par poignée, cibles bleues et aperçu de dépôt, ré-ancrage des fenêtres flottantes internes.
- Verrouillage des gestes de déplacement et redimensionnement ; stress et tests de non-régression adaptés.

## Non publié — blocage Windows Code Integrity

- `DEBLOQUER.cmd` : assistant Smart App Control distinct, informations en lecture seule et ouverture de Sécurité Windows sur confirmation, sans changement automatique de politique.

- Diagnostic ciblé des événements 3033/3077 après échec Cargo, affichage de la politique via CiTool en lecture seule et conservation du code de retour initial.
- Tests de filtrage des événements et CI Windows dédiée ; aucune désactivation des protections.

- Lanceur Windows : diagnostic détaillé par étape et code de retour.

## Non publié — lanceur Windows

- Mise à jour Git fast-forward avant compilation et lancement Release ; arrêt et pause sur erreur.

## Non publié — préférences à onglets

- Interface, Éditeur et Aide, sans accordéon ; brouillon et actions partagés.
- Aperçu 3D clairement séparé des futurs réglages du jeu exporté, identifiants de dock inchangés.
- Contraste du texte des onglets sélectionnés et test de navigation des préférences.

## Non publié — préférences générales modales

- L'engrenage ouvre un dialogue interne centré et fixe, au-dessus de la vue courante, avec arrière-plan assombri et bloqué.
- Préférences, appliquer/annuler/défaut/enregistrer et accès au panneau Moteur conservés ; fermeture par bouton, Échap ou clic extérieur.
- Deux tests d'interaction ajoutés et trois captures de la modale (clair/sombre/compact), 16 captures au total.

## Non publié — atelier permanent et panneaux ancrables

- Explorateur à gauche ; hiérarchie/calques, propriétés/moteur et console/debug/performances/stress groupés autour de la scène.
- Cinq zones, glissement des onglets, aperçu, redimensionnement, repli/épinglage, fermeture, flottant et viewport natif indépendant.
- Disposition versionnée et restauration automatique, mode compact indépendant, préférence console compatible.
- Stress de disposition intégré aux cinq charges, tests d'interaction et quatre captures supplémentaires ; fonctions 3D/projet encore EN DEV.

## Non publié — navigation compacte et plus rapide

- Déploiement des menus sur 60 ms au lieu de 160, glissement de trois points et marges réduites.
- Éditeur direct ; Apprendre regroupe Guide et Exemples ; Diagnostic regroupe Debug et Performances.
- Onglets contextuels directs, fonctions et six pages préservées, tests de navigation et d'animation adaptés.

## Non publié — effet ascenseur des menus

- Déploiement vertical de 0 à 100 %, glissement de huit points et fondu sur 160 ms pour tous les menus utilisant le helper commun.
- Ancrage adapté au sens d'ouverture ; actions bloquées pendant le mouvement, fermeture immédiate.
- Deux tests supplémentaires, dont contrôle de la couche réellement peinte et des clics ; formatage précédent corrigé.

## Non publié — compilation des dégradés

- Correction de l'erreur E0283 : passage direct du mesh à Painter::set, sans conversion ambiguë.
- Formatage Rust actualisé ; rendu et tests existants inchangés.

## Non publié — niveaux visuels des panneaux

- Dégradés directionnels du bandeau et des trois docks, groupes de données en retrait, titres compacts.
- Tuiles statiques pour les catégories de fichiers ; aucun retour des traits de séparation.
- Test des dégradés et vérification des pixels haut/bas sur la capture native.

## Non publié — contraste et relief des panneaux

- Fonds réellement distincts pour hiérarchie, inspecteur et fichiers, en clair et sombre.
- Ombres douces et dégradé intérieur de la scène, sans traits supplémentaires.
- Correction du redimensionnement des docks à contenu vide ; contrôle des couleurs et de l'ombre sur la capture native.

## Non publié — surfaces et séparations discrètes

- Retrait des lignes de séparation au repos, des contours de scène et des rayures de l'inspecteur.
- Fonds différenciés, espaces entre groupes et poignées de redimensionnement visibles au survol.
- Animation et interactions conservées, deux tests supplémentaires, formatage précédent corrigé.

## Non publié — menus sobres et animés

- Deux rangées en mode large, outils contextuels et utilitaires réunis, icônes seules pour filtre et réglages.
- Fondu d'ouverture des dropdown sur 160 ms et rotation de la flèche ; fermeture immédiate.
- Entrées des menus plus aérées, groupes lisibles, cadres et explications répétitives allégés.
- Test de l'opacité réelle du popup, contrôles géométriques et clics conservés ; aucune nouvelle dépendance.

## Non publié — menus déroulants et filtres

- Menus textuels déroulants, indication active discrète, trait lumineux et palette bleu nuit.
- Engrenage Réglages, entonnoir Fenêtres, cinq filtres et navigation adaptative.
- Badge EN DEV insécable ; stress de l'interface placé avant les métriques non disponibles.
- Tests d'interaction des menus et des filtres, tests et captures existants conservés.

## Non publié — correction de disposition

- Corrige le bandeau supérieur qui occupait la fenêtre : rangées à hauteur bornée et espace central préservé.
- Flèches de sous-menu tracées directement, marges du titre ajustées.
- Test de géométrie et visibilité sur six configurations ; assertions ajoutées au smoke natif.

## Non publié — barre de titre et navigation

- Décorations système remplacées par une barre Asterive, commandes natives, déplacement et resize.
- Navigation plus aérée, Réglages/Vue/Fenêtres en haut à droite et sous-menus contextuels.
- Mode de secours --native-titlebar, tests des commandes et des huit bords ; aucune dépendance nouvelle.

## Non publié — panneaux contextuels

- Hiérarchie et calques, inspecteur de propriétés, fichiers du projet, uniquement dans Éditeur.
- Docks masquables, redimensionnables, disposition compacte flottante.
- États vides EN DEV, sans faux objets, valeurs ou fichiers ; trois tests supplémentaires et une capture.

## Non publié — organisation des espaces

- Éditeur dégagé, menu Projet contextuel et journal compact optionnel.
- Catalogue exclusif à Exemples, préférences et paramètres exclusifs à Réglages.
- Console détaillée dans Debug, stress centralisé dans Performances.
- Test de non-régression des contrôles rendus par page.

## Non publié — harmonisation visuelle

- Logo de la maquette, intégré à l'en-tête et à l'icône de fenêtre.
- Onglets, cartes d'exemples, paramètres et console redessinés ; texte plus lisible.
- Disposition adaptative, thèmes clair et sombre conservés ; aucun rendu 3D fictif.
- Deux tests supplémentaires et dix captures de contrôle prévues.

## Non publié — compatibilité compilateur

- Huit épaisseurs de trait explicitement f32, sans changement de rendu.
- Formatage Rust et refus des avertissements d'incompatibilité future dans le code Asterive.

## 0.1.0-dev — interface native initiale (11 décembre 2026)

- Six espaces en français, panneaux latéraux, console, scène vierge et indicateurs EN DEV rouges.
- Sept exemples documentés, dont trois schémas 2D interactifs.
- Préférences d'interface, diagnostic et export local, stress d'état à cinq charges.
- Tests noyau, rendu headless et smoke natif, workflows Windows/Linux.
- Renderer 3D non implémenté ; validation CI et matérielle nécessaire.

## Initialisation documentaire

- Création de l'identité Asterive Engine et d'une base Git indépendante.
- Définition du périmètre graphique, de l'architecture candidate, de la roadmap et de la stratégie de validation.
- Ajout des instructions permanentes de développement et d'un contrôle documentaire CI.
- Aucun code moteur, binaire, benchmark ou portage n'est inclus à ce stade.

- Lanceur : détection et installation assistée des prérequis Windows manquants.
