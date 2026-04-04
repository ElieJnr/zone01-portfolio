# Exercice 00 - Modification de Variable

## Contexte du Projet

Ce projet "Hole-In-Bin" est une plateforme d'apprentissage conçue pour enseigner les fondamentaux de la rétro-ingénierie et de l'exploitation de binaires. L'objectif principal est de développer des compétences en exploitation binaire et reverse engineering en analysant et exploitant des vulnérabilités dans des fichiers binaires fournis.

## Objectif de l'Exercice

Cet exercice est complété lorsque vous voyez le message "you have change the 'modified' variable".

## Analyse Technique

### Investigation Initiale

D'abord, j'ai examiné le binaire pour comprendre sa structure et localiser la variable cible :

```bash
cat README.txt
# Sortie : This level is completed when you see the "you have change the 'modified' variable" message.

objdump -g bin | grep modified
# Sortie : int volatile modified /* 0x5c */;
```

La commande `objdump -g` révèle qu'il existe une variable nommée `modified` à l'offset `0x5c`.

### Analyse du Binaire

La variable est située à l'offset `0x5c`, ce qui correspond à `0x5c000000` dans la représentation binaire en raison du format little-endian.

**Explication du format little-endian :**
- En architecture x86, les valeurs multi-octets sont stockées avec l'octet le moins significatif en premier
- Ainsi `0x5c` devient `5c 00 00 00` en mémoire

### Méthode d'Exploitation

1. **Ouvrir le binaire dans un éditeur hexadécimal** :
   ```bash
   vim bin 
   :%!xxd
   ```

2. **Localiser la cible** :
   ```
   /5c00
   ```
   Le motif a été trouvé à l'offset `0x400`.

3. **Modifier la valeur** :
   - Remplacer `5c00 0000` par `0000 0000`
   - Cela change la valeur initiale de la variable

4. **Reconvertir et sauvegarder** :
   ```bash
   :%!xxd -r 
   :x!
   ```

5. **Exécuter le binaire modifié** :
   ```bash
   ./bin
   # Sortie : you have change the 'modified' variable
   ```

## Concepts Clés Expliqués

### Modification de Variable
- **Principe** : Manipulation directe des données binaires pour changer le comportement du programme
- **Impact** : En modifiant la valeur initiale d'une variable, nous contournons les vérifications du programme

### Format Little-Endian
- **Définition** : Méthode de stockage où l'octet le moins significatif est stocké en premier
- **Exemple** : `0x12345678` devient `78 56 34 12` en mémoire
- **Importance** : Crucial pour localiser et modifier correctement les valeurs en mémoire

### Édition Hexadécimale
- **Outil xxd** : Convertit les fichiers binaires en représentation hexadécimale lisible
- **Processus** : Permet de visualiser et modifier directement les octets du fichier

## Remédiation

### Pour les Développeurs
- **Validation d'entrée** : Implémenter des vérifications de limites appropriées
   - Objectif : Éviter les débordements de mémoire, injections, etc.
   - Comment ?
      - Vérifier la taille, le type et le contenu des données reçues.
      - Exemple : ne jamais supposer qu’un champ ne dépassera jamais 32 caractères ; toujours vérifier.
- **Protection mémoire** : Utiliser des canaris de pile et ASLR
   - Les canaris de pile sont comme une alarme placée juste avant l’adresse de retour d’une fonction : si quelqu’un essaie de déborder la mémoire (buffer overflow), cette alarme est déclenchée car sa valeur change.
   - Cela permet de détecter les tentatives d’attaque avant que le programme ne soit détourné.
   - ASLR (Address Space Layout Randomization) rend l’adresse des données et du code en mémoire aléatoire à chaque lancement du programme.
   - Du coup, même si un pirate connaît une faille, il ne peut pas facilement deviner où injecter son code.
   - Ensemble, ces techniques rendent les attaques mémoire beaucoup plus difficiles.
- **Intégrité du code** : Implémenter des sommes de contrôle ou signatures numériques pour détecter les modifications
   - Checksum / Hash (e.g. SHA-256) :
      - Calculé sur le fichier binaire ou des parties critiques.
      - Si le fichier est modifié, le hash ne correspond plus.
   - Signature numérique :
      - Le binaire est signé avec une clé privée ; l’application ou le système vérifie la signature avec la clé publique.
      - Garantit que le fichier vient d’un éditeur de confiance et n’a pas été altéré.

### Mesures de Sécurité
- **Checksums** : Vérifier l'intégrité du binaire au démarrage
- **Obfuscation** : Rendre la localisation des variables critiques plus difficile
- **Protection contre l'édition** : Utiliser des techniques anti-tampering

## Outils Utilisés

- **objdump** : Analyse de la structure binaire et des symboles
- **vim avec xxd** : Édition hexadécimale du binaire
- **Commandes shell** : Exécution et vérification

## Clause Éthique
Cet exercice a été réalisé dans un environnement d'apprentissage sûr, isolé et autorisé (« Hole-In-Bin »). Toutes les activités de rétro-ingénierie respectent les normes éthiques et légales. Les techniques présentées ici sont exclusivement destinées à des fins pédagogiques et ne doivent en aucun cas être appliquées à des logiciels ou systèmes non autorisés. Une divulgation responsable est essentielle lorsqu'on découvre des vulnérabilités dans des logiciels utilisés en conditions réelles.
