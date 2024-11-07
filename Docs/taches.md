Pour répartir ce projet de ray tracing entre trois personnes, voici une division en trois grandes tâches :

---

### **Tâche 1 : Structure de base du Ray Tracer et Rendu d’Image et Documentation**
**Responsable : Groupe 1**
**membres : (Gaby, Babacar)**
- **Objectif principal** : Établir les fondations du ray tracer, gérer les rayons pour chaque pixel, définir le système de rendu d’image `.ppm`.
- **Sous-tâches** :
  - **Structure de base et caméra** :
    - Définir les structures principales (caméra, rayon, scène, pixel).
    - Développer le calcul de rayons depuis la caméra vers chaque pixel.
    - Gérer la configuration de la caméra (position, angle, perspective).
  - **Rendu d’image en `.ppm`** :
    - Implémenter l'exportation d’image en format `.ppm` avec une résolution paramétrable.
  
---

### **Tâche 2 : Objets Géométriques et Gestion des Lumières/Ombres** 
**Responsable : Groupe 2**
**membres : (Ousmane, Elie)**
- **Objectif principal** : Implémenter les classes pour les objets géométriques (sphère, cube, plan, cylindre), ainsi que la gestion des sources de lumière et des ombres.
- **Sous-tâches** :
  - **Objets géométriques** :
    - Créer les classes et méthodes pour chaque objet (sphère, cube, plan, cylindre) en incluant le calcul d'intersections avec les rayons.
    - Configurer des paramètres comme la position, la taille, la couleur, la réflectivité et la réfraction pour chaque objet.
  - **Sources de lumière et ombres** :
    - Implémenter des types de lumière de base (ponctuelle) et les placer dans la scène.
    - Calculer les ombres en fonction des objets et sources de lumière.

---

### **Tâche 3 : Création de Scènes, Optimisation, et Fonctionnalités Avancées**
**Responsable : Groupe 3**
**membres : (Aliou, Emmanuel)**
- **Objectif principal** : Créer des scènes avec les objets et la lumière, optimiser le rendu, ajouter des commandes pour personnaliser la résolution, et éventuellement des effets avancés.
- **Sous-tâches** :
  - **Création des scènes** :
    - Configurer les scènes avec différents objets et paramètres de lumière.
    - Positionner et ajuster les objets, la luminosité, et la caméra pour créer des scènes variées.
  - **Optimisation et commandes** :
    - Améliorer les performances du rendu pour des résolutions élevées.
    - Ajouter des options de commande pour ajuster la résolution, activer ou désactiver certaines fonctionnalités.
  - **Fonctionnalités avancées (optionnel)** :
    - Implémenter des effets avancés comme la texture, les reflets, et les réfractions.

---

### **Résumé des Interdépendances**
1. **Structure de base** (Groupe 1) : nécessaire pour le rendu des objets (gérés par Groupe 2) et pour configurer la caméra dans les scènes finales (Groupe 3).
2. **Objets géométriques et lumière/ombres** (Groupe 2) : peuvent être ajoutés aux scènes par Personne 3 une fois la configuration de base et les objets créés.
3. **Scènes, optimisation et commandes** (Groupe 3) : une fois que la structure de base, les objets, et les sources de lumière sont définis, la scène peut être configurée et optimisée.