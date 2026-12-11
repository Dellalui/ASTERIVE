//! Educational examples. A schematic is never advertised as a 3D result.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Example {
    Geometry,
    Lighting,
    Bloom,
    Terrain,
    Atmosphere,
    Stress,
    Particles,
}

impl Example {
    pub const ALL: [Self; 7] = [
        Self::Geometry,
        Self::Lighting,
        Self::Bloom,
        Self::Terrain,
        Self::Atmosphere,
        Self::Particles,
        Self::Stress,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Self::Geometry => "Géométrie et projection",
            Self::Lighting => "Éclairage directionnel",
            Self::Bloom => "Halo et bloom",
            Self::Terrain => "Terrain, chunks et LOD",
            Self::Atmosphere => "Atmosphère et ciel",
            Self::Stress => "Scène de stress",
            Self::Particles => "Particules et effets",
        }
    }

    pub fn summary(self) -> &'static str {
        match self {
            Self::Geometry => "Sommets, arêtes et rotation d'un cube.",
            Self::Lighting => "Pourquoi une surface devient claire ou sombre.",
            Self::Bloom => "Comment une zone lumineuse diffuse autour d'elle.",
            Self::Terrain => "Réduire le travail sur les objets éloignés.",
            Self::Atmosphere => "Diffusion de la lumière et couleur du ciel.",
            Self::Stress => "Charges reproductibles et diagnostic.",
            Self::Particles => "Effets visuels et durée de vie des ressources.",
        }
    }

    pub fn explanation(self) -> &'static str {
        match self {
            Self::Geometry => {
                "Un maillage décrit des sommets et des faces. La projection transforme les positions 3D en coordonnées de l'écran. Ce schéma trace les arêtes d'un cube avec une rotation et une projection orthographique ; il ne rend ni profondeur, ni matériau."
            }
            Self::Lighting => {
                "Dans le modèle diffus de Lambert, la lumière dépend du produit scalaire entre la normale de la surface et la direction vers la lumière. Une surface perpendiculaire aux rayons reçoit davantage de lumière. L'angle de 90° donne une incidence nulle."
            }
            Self::Bloom => {
                "Le bloom sélectionne les zones lumineuses puis diffuse leur énergie visuelle dans les pixels voisins. Il n'agrandit pas l'objet et ne constitue pas un éclairage physique. Ici, plusieurs disques concentriques illustrent le principe ; aucune passe HDR n'est exécutée."
            }
            Self::Terrain => {
                "Le niveau de détail (LOD) simplifie les objets lointains. Les chunks permettent de charger et de libérer des régions. Il faudra mesurer la mémoire, les transitions et les raccords entre résolutions."
            }
            Self::Atmosphere => {
                "La lumière traverse un milieu de densité variable. La diffusion dépend de la longueur d'onde, du trajet et de l'angle. Le futur exemple distinguera atmosphère locale et vide spatial."
            }
            Self::Stress => {
                "Un scénario de stress fixe la charge et les actions pour comparer des résultats. Les cinq charges actuelles testent uniquement les transitions d'interface ; la géométrie, le GPU et la mémoire du futur moteur ne sont pas mesurés."
            }
            Self::Particles => {
                "Les effets reposent sur des particules à durée de vie limitée. Leur émission, simulation, rendu et libération doivent être bornés. Aucun système de particules n'est encore actif."
            }
        }
    }

    pub fn has_diagram(self) -> bool {
        matches!(self, Self::Geometry | Self::Lighting | Self::Bloom)
    }
}

pub fn lambert(angle_degrees: f32) -> f32 {
    if !angle_degrees.is_finite() {
        return 0.0;
    }
    angle_degrees.clamp(0.0, 180.0).to_radians().cos().max(0.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn incidence_changes_with_angle() {
        assert!((lambert(0.0) - 1.0).abs() < 1e-6);
        assert!((lambert(60.0) - 0.5).abs() < 1e-6);
        assert_eq!(lambert(90.0), 0.0);
        assert_eq!(lambert(180.0), 0.0);
        assert_eq!(lambert(f32::NAN), 0.0);
    }

    #[test]
    fn catalogue_is_explicit_about_demo_status() {
        assert_eq!(Example::ALL.iter().filter(|e| e.has_diagram()).count(), 3);
        assert!(!Example::Terrain.has_diagram());
        assert!(!Example::Stress.has_diagram());
    }
}
