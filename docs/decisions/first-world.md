# Première vue 3D de l’éditeur

Le rendu utilise le périphérique wgpu déjà créé par eframe et une passe personnalisée dans le rectangle central. Un triangle couvrant la vue lance un rayon par pixel pour intersecter le cube unité et le plan de référence. Le cube est prioritaire sur la grille. Les quatre caméras observent les mêmes primitives, une seule vue est rendue. Aucune nouvelle dépendance. Bevy ajouterait un second cycle applicatif, un maillage de grille étendu multiplierait les segments et les erreurs aux grandes distances.

La caméra, le pivot, la distance et le calcul du pas utilisent des f64 CPU. La phase de grille modulo dix cases est calculée avant conversion en f32. Le shader travaille dans un repère local et reçoit aussi la position de l’œil relativement au cube fixe en zéro pour l’intersection. Ce choix évite d’exiger des doubles GPU. Un f64 reste fini, le détail inférieur à la résolution numérique se perd et les objets très lointains sont limités par la précision GPU. Pour plusieurs objets mobiles, il faudra les recentrer en f64 avant conversion.

Cette première passe analytique ne fournit ni import de maillage ni tampon de profondeur partagé. Une passe de géométrie avec profondeur sera nécessaire pour généraliser le rendu. Le tampon uniforme de 96 octets est réutilisé. Le pipeline suit la durée de vie du renderer egui.
