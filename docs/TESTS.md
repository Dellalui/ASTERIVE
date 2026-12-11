# Tests, stress et performances

Statut : protocole prévu ; aucun test Rust, GPU ou Android n'existe encore. La première CI doit vérifier la documentation ; les workflows Rust seront ajoutés à A01 et exécutés dès que le code existe.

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
