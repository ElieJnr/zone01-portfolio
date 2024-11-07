Pour répartir ce projet de ray tracing entre cinq personnes, voici une répartition des tâches qui permet à chaque membre de l’équipe de progresser sans dépendre des autres. Chaque membre peut travailler sur des éléments indépendants, puis intégrer leurs contributions lors de la phase d’assemblage finale.

### Répartition des tâches pour une équipe de 5 personnes

---

#### **Personne 1 : Structure de base du Ray Tracer et Gestion des Rayons** : Emmanuel
- **Objectif principal** : Établir la structure de base du ray tracer, gérer les rayons pour chaque pixel, et définir le système de rendu d’image `.ppm`.
- **Tâches** :
  - **Structure de base** :
    - Définir les structures principales (caméra, rayon, scène, pixel).
    - Développer le système de calcul de rayons depuis la caméra vers chaque pixel.
  - **Rendu d'image en format `.ppm`** :
    - Implémenter la fonction de sortie d’image `.ppm`.
    - Ajouter une fonctionnalité pour spécifier la résolution de sortie.
  - **Gestion de la caméra** :
    - Implémenter les fonctionnalités pour positionner la caméra et ajuster son angle.
    - Permettre la prise en compte de différentes perspectives de caméra pour les scènes.
  - **Documentation** :
    - Expliquer comment fonctionne la structure de base du ray tracer.
    - Documentation sur l’utilisation des fonctions de la caméra.

---

#### **Personne 2 : Création des Objets Géométriques** : Babacar
- **Objectif principal** : Implémenter les classes pour les objets géométriques : sphère, cube, plan plat, et cylindre.
- **Tâches** :
  - **Implémentation des objets** :
    - Créer les classes et méthodes pour la **sphère** avec gestion des intersections de rayons.
    - Créer les classes et méthodes pour le **cube** avec gestion des faces.
    - Implémenter le **plan plat** en tant que surface infinie.
    - Implémenter le **cylindre** avec calcul de l’intersection de rayon.
  - **Paramètres d'objets** :
    - Ajouter des paramètres configurables (position, taille, couleur) pour chaque objet.
    - Permettre l’ajustement de la réflectivité et de la réfraction.
  - **Documentation** :
    - Expliquer comment créer et configurer chaque objet.
    - Exemples de création de chaque objet avec des paramètres.

---

#### **Personne 3 : Gestion de l’Éclairage et des Ombres** : Gaby
- **Objectif principal** : Gérer les sources de lumière, la luminosité, et le calcul des ombres pour les objets.
- **Tâches** :
  - **Sources de lumière** :
    - Créer des types de lumière de base (lumière ponctuelle).
    - Développer une méthode pour placer et ajuster l’intensité des sources de lumière.
  - **Gestion des ombres** :
    - Calculer les ombres en fonction de la position des objets par rapport aux sources de lumière.
    - Implémenter des ombres douces ou nettes en fonction des paramètres de lumière.
  - **Luminosité et ambiance** :
    - Permettre le contrôle de la luminosité globale et de l’intensité de chaque source de lumière.
  - **Documentation** :
    - Expliquer comment ajouter des sources de lumière et ajuster leurs paramètres.
    - Documentation sur l’ajustement des ombres et de la luminosité dans une scène.

---

#### **Personne 4 : Création et Personnalisation des Scènes** : Ousmane
- **Objectif principal** : Créer les différentes scènes décrites dans le projet et permettre la personnalisation de chaque scène.
- **Tâches** :
  - **Création des scènes** :
    - Créer les scènes avec une seule sphère, un cube et un plan, et la scène complète (cube, sphère, cylindre, plan).
    - Positionner et ajuster les objets pour chaque scène en fonction des spécifications.
  - **Configuration des paramètres de scène** :
    - Permettre la modification des paramètres de luminosité, de couleur, et d’angle de caméra pour chaque scène.
  - **Changement de perspective** :
    - Créer une méthode pour ajuster la position de la caméra pour la vue alternative dans la scène finale.
  - **Documentation** :
    - Expliquer comment configurer et personnaliser chaque scène.
    - Documentation sur l’ajustement de la luminosité, des objets et de la caméra.

---

#### **Personne 5 : Optimisation, Commandes, et Documentation Finale**
- **Objectif principal** : Améliorer les performances, implémenter des options de commande, gérer les fonctionnalités avancées, et rédiger la documentation finale.
- **Tâches** :
  - **Optimisation** :
    - Optimiser le rendu pour différentes résolutions et images haute résolution.
    - Mettre en place des optimisations pour réduire le temps de calcul des intersections et du rendu.
  - **Gestion des commandes** :
    - Implémenter des options de ligne de commande pour ajuster la résolution, activer ou désactiver les textures et reflets.
  - **Fonctionnalités avancées (Bonus)** :
    - Ajouter des effets bonus (textures, réflexions, et réfractions).
    - Implémenter des flags en ligne de commande pour activer ou désactiver les fonctionnalités avancées.
  - **Documentation finale** :
    - Compiler la documentation complète expliquant chaque fonctionnalité et les paramètres disponibles.
    - Inclure des exemples de commandes et de scénarios d'utilisation.

---

### Résumé des Interdépendances

1. **Structure de base du ray tracer** (Personne 1 : Emmanuel ) devrait être en place pour que le rendu des objets fonctionne bien, mais chaque membre peut travailler de manière indépendante sur ses parties (objets, lumière, etc.).
2. **Objets géométriques** (Personne 2: Babacar) peuvent être testés indépendamment, puis ajoutés aux scènes finales (Personne 4).
3. **Lumière et ombres** (Personne 3 : Gaby) peuvent être implémentées une fois que les objets et la structure de base sont en place.
4. **Création de scènes** (Personne 4: Ousmane) assemble les objets, lumière, et caméra pour produire les images finales.
5. **Optimisation et commandes** (Personne 5) pourront se baser sur l’ensemble des fonctionnalités pour ajuster les performances et ajouter des options.

Chaque membre documente et teste indépendamment leurs contributions, ce qui assure que tous les éléments sont fonctionnels avant l’intégration finale et le rendu des scènes de test.