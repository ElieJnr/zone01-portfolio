# Filler

## Présentation

Ce projet implémente un jeu de stratégie sur grille où deux joueurs s'affrontent pour occuper le maximum de terrain. Chaque joueur place des pièces sur la grille de manière stratégique pour maximiser sa zone de contrôle tout en bloquant les déplacements de l'adversaire. Le but est d'occuper le plus de cases possible tout en minimisant les options de l'adversaire, en utilisant un algorithme de placement intelligent.

## How to Run

### Prérequis

- **Rust** : Assurez-vous d'avoir Rust installé sur votre machine. Vous pouvez l'installer via [rust-lang.org](https://www.rust-lang.org/).
- Clonez le projet :

  ```bash
  git clone https://learn.zone01dakar.sn/git/emalo/filler.git
  cd filler
  ```

### Exécution

Pour compiler et exécuter le projet, utilisez la commande suivante et assurer vous d'avoir télècharger le zip fournit par l'intra :

```bash
cargo build
```

Ensuite selon la ou vous avez placer le dossier filler vous pouvez ecrire cette commande dans le terminal:

```bash
cd docker_images
./linux_game_engine -f maps/choix_de_la_map -p1 linux_robots/choix_du_robot -p2 chemin_vers_notre_solution
```

## Explication de l'Algorithme de Placement

### Objectif de l'Algorithme

L'algorithme `place_here` a pour but de maximiser l'occupation de la grille tout en contrôlant le centre du plateau et en gardant une distance raisonnable par rapport à l'adversaire pour éviter d'être bloqué rapidement.

### Détails de l'Algorithme `place_here`

L'algorithme repose sur trois principes clés :
1. **Contrôle du centre** : Cibler les cases autour du centre du plateau pour optimiser la répartition des pièces.
2. **Distance de l'adversaire** : Éviter une trop grande proximité avec l’adversaire pour ne pas être bloqué.
3. **Distance combinée** : Calculer une distance pondérée qui équilibre le placement autour du centre et l'éloignement de l'adversaire.

**Étapes de l'algorithme `place_here` :**

1. **Détection de la Position de l’Adversaire**  
   On parcourt la grille pour identifier les coordonnées actuelles de l’adversaire.

2. **Calcul du Centre de la Grille**  
   Le centre est calculé une fois au début, offrant un point de référence pour cibler la zone centrale.

3. **Évaluation des Cases Libres**  
   Pour chaque case libre de la grille, on calcule :
   - La **distance au centre** (attractif).
   - La **distance à l'adversaire** (à minimiser avec modération pour éviter les confrontations trop proches).

4. **Calcul de la Distance Combinée**  
   Une "distance combinée" est calculée en additionnant deux fois la distance à l'adversaire et la distance au centre. Cela permet d’équilibrer les objectifs de proximité au centre et de distance de l’adversaire.

5. **Choix de la Meilleure Case**  
   La case ayant la plus faible distance combinée est sélectionnée pour le placement.

En suivant cette logique, l'algorithme cherche à contrôler le plateau en se rapprochant stratégiquement du centre tout en évitant d'être bloqué par l'adversaire. Cette méthode assure un équilibre entre contrôle de l’espace et sécurité face à l’adversaire.

