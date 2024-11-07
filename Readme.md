# RT

```ray_tracer/
├── src/
│   ├── main.rs                  // Point d'entrée du programme
│   ├── renderer/                // Module pour la gestion du rendu
│   │   ├── mod.rs               // Point d'entrée du module renderer
│   │   ├── ray_tracer.rs        // Moteur de rendu principal
│   │   └── ppm_output.rs        // Fonction pour générer un fichier .ppm
│   ├── scene/                   // Module pour la scène, les objets, et les lumières
│   │   ├── mod.rs               // Point d'entrée du module scène
│   │   ├── scene.rs             // Configuration de la scène
│   │   ├── camera.rs            // Gestion de la caméra
│   │   ├── light.rs             // Définition des sources de lumière
│   │   └── objects/             // Sous-module pour les objets de la scène
│   │       ├── mod.rs           // Point d'entrée pour le sous-module objets
│   │       ├── sphere.rs        // Définition et logique de l'objet sphère
│   │       ├── cube.rs          // Définition et logique de l'objet cube
│   │       ├── plane.rs         // Définition et logique de l'objet plan
│   │       └── cylinder.rs      // Définition et logique de l'objet cylindre
│   ├── math/                    // Module pour les calculs mathématiques
│   │   ├── mod.rs               // Point d'entrée pour le module mathématiques
│   │   ├── vector.rs            // Opérations vectorielles
│   │   ├── ray.rs               // Définition du rayon, réflexion et réfraction
│   │   └── color.rs             // Gestion des couleurs et des opérations associées
│   ├── utils/                   // Module pour les utilitaires
│   │   ├── mod.rs               // Point d'entrée du module utils
│   │   └── settings.rs          // Fonctions pour la gestion des paramètres (résolution, luminosité)
└── README.md                    // Documentation et guide utilisateur
```