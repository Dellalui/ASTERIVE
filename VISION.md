# Asterive — Vision

## Mission

Construire un moteur graphique 3D générique en Rust, capable de produire des scènes temps réel stables, mesurables et configurables. La priorité est la qualité du socle, pas l'accumulation de fonctionnalités visibles.

## Identité du projet

- Nom : Asterive Engine.
- Dépôt cible : `Dellalui/ASTERIVE`, indépendant de Brume.
- Langage : Rust natif ; shaders WGSL si la pile wgpu est retenue.
- Public cible initial : développeur du moteur et utilisateurs techniques ; futur moteur de jeu généraliste.
- Documentation et interface utilisateur en français ; identifiants de code en anglais.

## Principes

1. Commencer petit : une fenêtre, une scène de référence, une caméra et des réglages réels.
2. Séparer logique de scène, ressources, rendu, entrées, interface et plateforme. Un seul noyau, plusieurs applications cibles.
3. Privilégier la simplicité et les bibliothèques éprouvées, sans réécrire gratuitement les couches bas niveau.
4. Concevoir pour les plateformes modestes : travail GPU/CPU borné, ressources libérées, budgets explicites.
5. Traiter le rythme d'image comme un objectif distinct des FPS moyens. Ne pas déduire la fluidité du seul compteur FPS.
6. Conserver des comportements déterministes et des paramètres versionnés. Chaque optimisation doit pouvoir être comparée et désactivée lorsque pertinent.

## Expérience utilisateur

Asterive doit être un atelier graphique pédagogique : une navigation simple, un laboratoire d'exemples, des paramètres progressifs et un diagnostic expliquant les problèmes et les corrections. Tout élément inachevé est explicitement marqué EN DEV en rouge. Une démonstration illustrative ne doit jamais être confondue avec un résultat du moteur. Une fonction générale a un espace de référence unique ; les autres pages ne la dupliquent pas. Apprendre réunit guide et exemples ; Diagnostic ouvre console, debug, performances et stress comme outils ancrables autour de la scène permanente. L'explorateur et les propriétés, ainsi que les paramètres du moteur distincts des préférences générales, appartiennent à cette même organisation modulable. La vue de travail reste dégagée, avec uniquement des commandes contextuelles. Les préférences générales s'ouvrent en boîte modale centrée à onglets, sans remplacer la vue courante. L'aperçu de travail ne configure pas le rendu du jeu exporté. Privilégier une identité sobre, des menus lisibles et des transitions courtes, sans effets spectaculaires ni animations permanentes.

## Hors périmètre initial

Aucun système JDR, inventaire, combat, PNJ, réseau, éditeur complet, construction, destruction, génération de planètes, physique avancée ou serveur. Ces chantiers n'entrent dans la roadmap que sur demande explicite, après validation du socle graphique. Asterive ne dépend pas de Brume et ne réutilise pas automatiquement ses sources ou ses assets.

## Cibles de qualité (non mesurées)

Objectif initial : 60 FPS stables sur une configuration PC de référence à définir, et mémoire résidente du processus inférieure à 2 Gio sur la scène standard après chargement. Les cibles doivent être interprétées avec résolution, GPU, pilote, paramètres, durée et périmètre mémoire documentés. Android aura ses propres budgets et tests thermiques.
