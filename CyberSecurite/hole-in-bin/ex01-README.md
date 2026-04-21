# Exercice 01 - Contournement de Comparaison

## Contexte du Projet

Dans le cadre du projet "Hole-In-Bin", cet exercice nous apprend à analyser et contourner les mécanismes de comparaison qui empêchent l'accès à certaines fonctionnalités d'un programme. Cette compétence est essentielle en reverse engineering pour comprendre la logique de contrôle des applications.

## Objectif de l'Exercice

Cet exercice est complété lorsque vous voyez le message "you have correctly modified the variable".

## Analyse Technique

### Investigation Initiale

Le binaire semble avoir une comparaison qui empêche l'affichage du message de succès.

### Analyse de Localisation des Chaînes

```bash
objdump -s bin | grep "you have"
# Sortie : 80485b8  6e740a00 796f7520 68617665 20636f72   nt..you have cor
```

**Décomposition de l'adresse** :
- `80485b8` : Contient `6e740a00` ("nt.." en ASCII)
- `80485bc` : Contient `796f7520` ("you " en ASCII) - 4 octets après la première adresse

Le message de succès commence à l'adresse `0x80485bc`.

**Explication du calcul d'adresse** :
- L'adresse de base est `0x80485b8`
- Le message "you have" commence 4 octets plus loin
- `0x80485b8 + 4 = 0x80485bc`

### Analyse de l'Assembleur

```bash
objdump -d bin | less
```

Comparaison critique trouvée :
```assembly
cmp    $0x62616364,%eax
```

Cette comparaison (`0x62616364` = "dcba" en ASCII) empêche l'exécution d'atteindre notre message de succès.

**Explication de la logique assembleur** :
- `cmp` : Compare deux valeurs
- `$0x62616364` : Valeur immédiate à comparer
- `%eax` : Registre contenant la valeur à tester
- Si les valeurs ne sont pas égales, le programme saute ailleurs

### Méthode d'Exploitation

1. **Ouvrir le binaire dans un éditeur hexadécimal** :
   ```bash
   vim bin
   :%!xxd
   ```

2. **Localiser la valeur de comparaison** :
   ```
   /6261
   ```
   Trouvé le motif `6463 6261` à la ligne `0x4a0`

3. **Neutraliser la comparaison** :
   - Remplacer `6463 6261` par `0000 0000`
   - Cela fait que la comparaison réussit toujours

4. **Sauvegarder et reconvertir** :
   ```bash
   :%!xxd -r
   :x!
   ```

5. **Exécuter avec n'importe quel argument** :
   ```bash
   ./bin anything 
   # Sortie : you have correctly modified the variable
   ```

## Concepts Clés Expliqués

### Sauts Conditionnels
- **Principe** : Instructions qui modifient le flux d'exécution basé sur des conditions
- **Impact** : Contrôlent quelles parties du code sont exécutées
- **Types** : `je` (jump if equal), `jne` (jump if not equal), etc.

### Encodage ASCII
- **0x62616364** représente "dcba" en ASCII inversé
- Chaque octet correspond à un caractère : `62`='b', `61`='a', `63`='c', `64`='d'

### Format Little-Endian
- Les valeurs sont stockées avec l'octet le moins significatif en premier
- Important pour localiser et modifier correctement les valeurs de comparaison

### Contournement de Comparaison
- **Technique** : Modifier les valeurs de comparaison pour altérer la logique du programme
- **Effet** : Forcer le programme à prendre le chemin d'exécution désiré

## Remédiation

### Mesures Préventives
- **Obfuscation** : Utiliser une logique de comparaison plus complexe
- **Vérifications d'intégrité** : Implémenter une vérification runtime des valeurs critiques
- **Anti-tampering** : Ajouter des sommes de contrôle pour détecter les modifications binaires
- **Intégrité du flux de contrôle** : Utiliser CFI pour empêcher les sauts non autorisés

### Techniques Avancées
- **Comparaisons multiples** : Utiliser plusieurs vérifications redondantes
- **Valeurs dynamiques** : Générer les valeurs de comparaison à l'exécution
- **Chiffrement** : Chiffrer les valeurs critiques

## Outils Utilisés

- **objdump** : Désassemblage et analyse des chaînes
- **vim avec xxd** : Édition hexadécimale
- **Correspondance de motifs** : Localisation des valeurs de comparaison critiques

## Applications Pratiques

Cette technique est utilisée dans :
- **Analyse de malware** : Comprendre les mécanismes de protection
- **Reverse engineering** : Contourner les vérifications de licence
- **Tests de sécurité** : Identifier les faiblesses dans la logique de validation