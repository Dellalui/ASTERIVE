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

L'Éditeur n'a plus de panneau de catalogue ou de réglages permanent. Projet est un sous-menu contextuel du bandeau et la grille est dans Vue. Les trois docks contextuels sont la hiérarchie/calques à gauche, l'inspecteur à droite et les fichiers du projet en bas. Le journal succinct optionnel n'affiche que le dernier événement réel et renvoie vers Debug. Le réglage existant console commande ce journal ; Debug reste accessible même si ce réglage est désactivé.

Le catalogue illustré appartient uniquement à Exemples. À partir de 1000 points logiques, il est dans un panneau gauche redimensionnable ; en dessous, un sélecteur compact le remplace. Apprendre contient les fiches et des liens ouvrant Exemples, pas un deuxième laboratoire. Debug contient la console complète, les filtres et les explications. Performances contient les cinq charges de stress ; l'exemple Stress renvoie vers cet espace. Réglages est l'unique propriétaire des préférences générales et des paramètres moteur, avec deux colonnes au-delà de 850 points disponibles et une colonne en dessous.

Le style bleu/cyan, le logo et les textes EN DEV sont conservés. Le renderer 3D reste indisponible.

### Panneaux contextuels

Le menu Fenêtres du bandeau de l'Éditeur permet de masquer/réafficher indépendamment chaque dock ou rétablir la disposition. À partir de 1240 × 700 points logiques, les trois panneaux sont visibles par défaut et redimensionnables. En dessous, des boutons ouvrent un seul panneau flottant à la fois, fermable et redimensionnable. Les choix sont conservés pendant la session ; les préférences persistées ne changent pas. Les autres espaces n'affichent aucun de ces docks.

La hiérarchie prévoit les objets, caméras, lumières et groupes ; les calques permettront de contrôler visibilité et verrouillage. L'inspecteur présente les futures lignes nom, type, calque, transformations, visibilité, matériau et composants, avec des valeurs absentes tant qu'aucun modèle de scène n'existe. L'explorateur annonce les catégories de fichiers (scènes, code Rust, shaders WGSL et ressources), sans inventer des chemins ou lire des fichiers hors projet. Toutes ces fonctions de scène/projet restent EN DEV ; seul le comportement des panneaux est implémenté.

### Barre de titre et menus

La fenêtre démarre sans les décorations du système. La première ligne conserve le logo et l'identité à gauche, avec réduire, agrandir/restaurer et fermer à droite. Glisser sur la zone de titre déplace la fenêtre ; le double-clic agrandit/restaure. Les bords et coins servent au redimensionnement en mode fenêtré. La maximisation et le plein écran sont distincts : agrandir/restaurer quitte d'abord le plein écran si nécessaire. Pour retrouver les décorations natives, relancer avec `cargo run --release -- --native-titlebar`. Le comportement du snap Windows et des différents compositeurs Linux doit encore être validé sur matériel réel.

En mode large, la navigation Éditeur, Apprendre et Diagnostic partage le titre. La deuxième ligne réunit les actions contextuelles (Projet/Scène, sélection d'exemple, ressources, Laboratoire, Outils de diagnostic, charge de stress) à gauche et les outils à droite (filtre Fenêtres, Vue et engrenage Réglages). En mode compact, la navigation occupe une rangée supplémentaire. Les contrôles existants sont déplacés, pas dupliqués ; les actions non réalisées restent EN DEV. Les préférences sont toujours éditées uniquement dans Réglages.

### Identité visuelle

Le logo `assets/branding/asterive.png` provient de la maquette d'interface Asterive approuvée le 11 décembre 2026. Le symbole A bleu avec arc orbital a été extrait de l'image générée dans la conversation, le fond sombre rendu transparent et les couleurs quantifiées. L'image de 64 × 64 est réutilisée dans l'en-tête et l'icône de fenêtre. Ce petit bitmap reprend le logo de référence, avec les limites de résolution de l'image source ; une version vectorielle haute définition pourra être créée ultérieurement si nécessaire.

### Correction de disposition du bandeau

Les lignes de navigation ont une hauteur réservée : titre de 54 points et ligne contextuelle/utilitaire de 32 points, avec rangée supplémentaire pour les menus en mode compact. Les deux zones de la ligne contextuelle ne partagent pas la hauteur du viewport. Le bandeau reste au-dessus de l'éditeur et les trois panneaux de travail demeurent accessibles. Les flèches des sous-menus sont dessinées avec des traits pour éviter les glyphes manquants.

### Menus textuels et filtre Fenêtres

Le logo et les menus Éditeur, Apprendre et Diagnostic partagent le titre sur les écrans larges (1200 points disponibles), sinon les menus occupent une rangée enroulable. Un clic ouvre le menu ; choisir une entrée ouvre l'espace ou le raccourci annoncé. Les zones de déplacement du titre sont distinctes des menus. La même ligne que les commandes contextuelles garde le filtre Fenêtres, Vue et l'engrenage Réglages à droite. Fenêtres et Réglages sont des icônes seules, identifiées au survol. Fenêtres est réservé à l'Éditeur : cocher/décocher indépendamment hiérarchie, calques, inspecteur, fichiers et journal. Les deux premières sections partagent le dock gauche ; s'il n'en reste aucune, il disparaît. En compact, un seul dock flotte à la fois, mais les deux sections peuvent coexister. Rétablir la disposition réinitialise les docks, pas la préférence du journal. Les préférences complètes restent dans Réglages. Le filtre reste ouvert pendant les sélections et se ferme par clic extérieur ou Échap. La ligne contextuelle Projet/Scène et ses équivalents restent accessibles. La présentation de l'inspecteur évite les badges fractionnés ; Performances présente le stress actif avant les métriques EN DEV.

### Animation et présentation des menus

Un clic ouvre progressivement le menu : l'opacité du popup complet évolue vers 100 % en 60 ms, avec une interpolation douce native d'egui. La flèche tourne vers le haut et revient à son orientation initiale à la fermeture. Le contenu conserve sa taille finale : le menu est révélé progressivement par clipping vertical, avec un glissement de trois points et un fondu sur 60 ms. Si le menu s'ouvre vers le haut faute de place, le mouvement est inversé. Les entrées deviennent interactives à la fin de l'ouverture ; la fermeture reste immédiate et les fonctions d'Échap/clic extérieur sont celles du popup natif. Le filtre reste ouvert pendant les choix. Les entrées ont une hauteur minimale de 24 points et des marges horizontales, avec groupes de commandes identifiés et survol discret. Les menus conservent leurs actions et leur organisation contextuelle. L'identité visuelle est plus sobre : trait continu, moins de cadres, aide des états vides disponible au survol.

### Séparations par surfaces

Les panneaux de scène, le bandeau, le journal et l'état de l'application utilisent des tons distincts sans traits permanents entre eux. Glisser sur les limites du dock reste possible : la poignée s'affiche au survol et pendant le redimensionnement. La scène n'a plus de contour décoratif et la grille conserve ses axes avec un contraste réduit. La hiérarchie et les calques sont espacés ; la grille de propriétés reste à deux colonnes, sans alternance de fonds. Les menus ouverts et les contrôles sélectionnés gardent un contour ou un indicateur quand il apporte une information. Les thèmes clair et sombre, le filtre et le fondu ne changent pas de comportement.

### Contraste et relief

La hiérarchie, l'inspecteur et les fichiers utilisent trois nuances de fond distinctes. La scène est légèrement en retrait grâce à une ombre intérieure progressive ; les menus ouverts et le message de scène ont une ombre douce. Aucun contour de panneau n'est réintroduit. Les limites de glissement restent visibles seulement au survol ou pendant le déplacement. Les docks vides conservent désormais la taille choisie au lieu de se rétracter au contenu.

### Niveaux visuels des panneaux

Les fonds des trois docks et du bandeau ne sont plus uniformes : une lumière douce venant du haut à gauche crée un dégradé progressif vers le bas. Les états vides de hiérarchie/calques et les propriétés se trouvent dans des groupes légèrement en retrait ; les quatre catégories de fichiers sont présentées comme des tuiles statiques, sans action ni faux fichier. Les titres sont plus compacts, les badges rouges EN DEV restent visibles. Le rendu des ombres de la scène, des menus et les poignées de redimensionnement ne changent pas. Les surfaces sont adaptées aux deux thèmes, sans nouveaux contours permanents.

### Effet ascenseur

Les menus de navigation, actions contextuelles, Vue et le filtre Fenêtres se déploient depuis leur bord d'ancrage. La hauteur visible augmente progressivement et le contenu descend légèrement (trois points au maximum), avec le fondu et la rotation de flèche déjà présents. Le menu ne repousse ni les autres commandes ni la scène. Les entrées restent inactives pendant les 60 ms d'ouverture ; elles retrouvent leur comportement normal à la fin du mouvement. Le filtre conserve ses cases à cocher multiples. Échap, clic extérieur et sélection ferment selon les règles existantes, immédiatement. L'ouverture vers le haut est adaptée à la place disponible.

### Organisation compacte des espaces

Le bandeau présente Éditeur, Apprendre et Diagnostic. Éditeur s'ouvre en un clic ; Apprendre propose Guide et Exemples ; Diagnostic propose Console et debug et Performances. Les pages existantes ne sont pas supprimées. Les onglets Guide/Exemples et Debug/Performances permettent de changer de sous-page directement, sans dropdown supplémentaire. Le catalogue et les démonstrations restent dans Apprendre > Exemples, les filtres d'erreurs dans la console, le choix de charge et le lien pédagogique du stress dans Performances. Les commandes Projet/Scène, Vue, le filtre et l'engrenage restent à leur place. Les menus sont plus denses (cibles de 26 points, entrées de 24 points minimum, police de 14 points) et l'ascenseur dure 60 ms, avec un glissement de trois points. Les actions ne sont plus retardées par une longue animation ; les entrées restent protégées tant que leur déplacement n'est pas terminé.
