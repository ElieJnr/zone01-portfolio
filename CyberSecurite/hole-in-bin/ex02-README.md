# Exercice 02 - Défi Variable d'Environnement

## Contexte du Projet

Cet exercice du projet "Hole-In-Bin" nous enseigne comment les programmes interagissent avec les variables d'environnement et comment contourner les vérifications de validation. C'est une compétence importante en cybersécurité pour comprendre les mécanismes de validation des entrées externes.

## Objectif de l'Exercice

Cet exercice est complété lorsque vous voyez le message "you have correctly modified the variable".

## Analyse Technique

### Investigation Initiale

```bash
cat README.txt
# Cet exercice est complété lorsque vous voyez le message "you have correctly modified the variable".

./bin
# Sortie : bin: please set the GREENIE environment variable

GREENIE=something ./bin 
# Sortie : Try again, you got 0x00000000
```

Le binaire nécessite la variable d'environnement `GREENIE` mais échoue même lorsqu'elle est définie, suggérant une validation de contenu spécifique.

**Explication des variables d'environnement** :
- Variables système disponibles pour tous les processus
- Utilisées pour configurer le comportement des programmes
- Accessibles via `getenv()` en C

### Analyse de Localisation des Chaînes

```bash
objdump -s bin | grep you
# Sortie : 8048618 796f7520 68617665 20636f72 72656374 you have correct
```

Le message de succès est situé à l'adresse `0x8048618`.

### Analyse de l'Assembleur

```bash
objdump -d bin | less
```

Comparaison critique trouvée près du message de succès :
```assembly
cmp    $0xd0a0d0a,(%eax)
```

Cette comparaison vérifie la valeur spécifique `0xd0a0d0a`.

**Décomposition de la valeur** :
- `0xd0a0d0a` peut être décomposée en différents arrangements d'octets
- En format little-endian : `0a 0d 0a 0d`
- Représente probablement une séquence de caractères spéciale

### Méthode d'Exploitation

1. **Identifier le motif de comparaison** :
   La valeur `0xd0a0d0a` peut être décomposée comme :
   - Différents arrangements d'octets `d0a0d0a`
   - Trouvée comme `3d0a 0d0a` dans le binaire

2. **Ouvrir le binaire dans un éditeur hexadécimal** :
   ```bash
   vim bin
   :%!xxd
   ```

3. **Localiser et modifier la comparaison** :
   ```
   # Rechercher le motif de comparaison
   # Trouvé : 3d0a 0d0a à l'offset 0x4e0
   ```

4. **Neutraliser la comparaison** :
   - Remplacer `3d` par `00`
   - Cela fait que la comparaison réussit toujours

5. **Sauvegarder et exécuter** :
   ```bash
   :%!xxd -r
   :x!
   GREENIE=something ./bin 
   # Sortie : you have correctly modified the variable
   ```

## Concepts Clés Expliqués

### Variables d'Environnement
- **Définition** : Variables système accessibles par les processus
- **Utilisation** : Configuration, paramètres de sécurité, chemins système
- **Manipulation** : `export VAR=value` ou `VAR=value program`

### Comparaisons Mémoire
- **Principe** : Validation du contenu des variables d'environnement
- **Méthode** : Le programme charge la variable et compare sa valeur
- **Vulnérabilité** : Comparaisons statiques peuvent être contournées

### Reconnaissance de Motifs Hexadécimaux
- **Valeurs complexes** : `0xd0a0d0a` représente une valeur de 4 octets
- **Recherche** : Identifier les motifs de comparaison dans le format binaire
- **Modification** : Altérer les opcodes de comparaison

### Contournement de Comparaison
- **Stratégie** : Modifier les opcodes de comparaison plutôt que les données
- **Avantage** : Plus simple que de deviner la valeur attendue
- **Efficacité** : Garantit le succès de la comparaison

## Remédiation

### Mesures de Sécurité
- **Validation d'entrée** : Valider correctement le contenu des variables d'environnement
- **Comparaisons sécurisées** : Utiliser des fonctions cryptographiques pour les comparaisons sensibles
- **Protection runtime** : Implémenter ASLR et protection de la pile
- **Obfuscation de code** : Rendre la rétro-ingénierie plus difficile

### Bonnes Pratiques
- **Validation multiple** : Plusieurs couches de vérification
- **Valeurs dynamiques** : Générer les valeurs attendues à l'exécution
- **Chiffrement** : Chiffrer les valeurs sensibles
- **Journalisation** : Enregistrer les tentatives d'accès suspectes

## Outils Utilisés

- **objdump** : Analyse de localisation des chaînes et désassemblage
- **vim avec xxd** : Modification binaire
- **Manipulation des variables d'environnement** : Tests de configuration

## Applications Réelles

Cette technique s'applique à :
- **Contournement de licences** : Programmes vérifiant les clés d'environnement
- **Tests de sécurité** : Validation des mécanismes de configuration
- **Analyse de malware** : Compréhension des vérifications d'environnement
- **Audit de sécurité** : Identification des faiblesses de validation