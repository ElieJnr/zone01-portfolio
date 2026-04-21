# Exercice 03 - Redirection du Flux de Contrôle

## Contexte du Projet

Dans le projet "Hole-In-Bin", cet exercice introduit le concept crucial de manipulation du flux de contrôle. Cette technique est fondamentale en exploitation binaire car elle permet de rediriger l'exécution du programme vers des fonctions non prévues par le développeur original.

## Objectif de l'Exercice

Cet exercice est complété lorsque vous voyez le message "code flow successfully changed".

## Analyse Technique

### Investigation Initiale

```bash
cat README.txt
# Cet exercice est complété lorsque vous voyez le message "code flow successfully changed".

./bin 
# Le programme attend une entrée mais rien ne se passe quand on en fournit une
```

Le binaire accepte des entrées mais ne produit aucune sortie visible, suggérant que le chemin de succès n'est pas exécuté.

### Analyse des Fonctions

```bash
objdump -d bin | less
```

**Fonctions découvertes** :
- `08048424 <win>` : Contient un appel `puts` mais n'est jamais appelée
- `08048438 <main>` : Le point d'entrée principal

La fonction `win` à l'adresse `0x08048424` contient le message de succès mais n'est pas appelée depuis `main`.

**Explication de la structure du programme** :
- **Point d'entrée** : Adresse où le programme commence l'exécution
- **Fonction main** : Fonction principale du programme
- **Fonction win** : Fonction "cachée" contenant le code de succès
- **Dead code** : Code présent mais jamais exécuté normalement

### Stratégie d'Exploitation

L'objectif est de rediriger l'exécution du programme de `main` vers `win` en modifiant le point d'entrée.

**Concept du point d'entrée** :
- Chaque programme ELF a un point d'entrée défini dans l'en-tête
- Cette adresse détermine où commence l'exécution
- En modifiant cette adresse, on peut changer complètement le comportement

### Méthode d'Exploitation

1. **Identifier les adresses** :
   - Point d'entrée actuel : `0x08048438` (main)
   - Fonction cible : `0x08048424` (win)

2. **Convertir au format little-endian** :
   - Adresse main : `0x08048438` → `38 84 04 08`
   - Adresse win : `0x08048424` → `24 84 04 08`

**Pourquoi little-endian ?** :
- Architecture x86 stocke les octets dans l'ordre inverse
- L'octet le moins significatif vient en premier
- `0x12345678` devient `78 56 34 12` en mémoire

3. **Ouvrir le binaire dans un éditeur hexadécimal** :
   ```bash
   vim bin
   :%!xxd
   ```

4. **Localiser et remplacer le point d'entrée** :
   ```
   /3884 0408
   # ou simplement
   /3884
   ```
   Remplacer `3884 0408` par `2484 0408`

5. **Sauvegarder et exécuter** :
   ```bash
   :%!xxd -r
   :x!
   ./bin
   # Sortie : code flow successfully changed
   ```

## Concepts Clés Expliqués

### Modification du Point d'Entrée
- **Principe** : Changer l'adresse où le programme commence l'exécution
- **Impact** : Contournement complet du flux de contrôle normal
- **Technique** : Modification directe de l'en-tête ELF

### Redirection de Fonction
- **Dead code** : Code présent mais non utilisé peut être activé
- **Analyse statique** : Identification des fonctions non appelées
- **Exploitation** : Utilisation de fonctionnalités cachées

### Adressage Little-Endian
- **Format** : Stockage avec l'octet le moins significatif en premier
- **Importance** : Crucial pour la modification correcte des adresses
- **Calcul** : Conversion entre représentation normale et stockage mémoire

### Analyse Statique
- **Désassemblage** : Utilisation d'outils pour comprendre la structure
- **Identification de fonctions** : Localisation de code non utilisé
- **Cartographie** : Compréhension de l'architecture du programme

## Remédiation

### Mesures Préventives
- **Control Flow Integrity (CFI)** : Implémenter CFI pour empêcher les sauts non autorisés
- **Signature de code** : Utiliser des signatures numériques pour détecter les modifications
- **Protection du point d'entrée** : Ajouter des vérifications d'intégrité au démarrage
- **Élimination du code mort** : Supprimer les fonctions inutilisées lors de la compilation

### Techniques Avancées
- **Obfuscation** : Masquer la structure réelle du programme
- **Polymorphisme** : Changer dynamiquement les adresses
- **Anti-debugging** : Techniques pour compliquer l'analyse
- **Checksums** : Vérification de l'intégrité à l'exécution

## Outils Utilisés

- **objdump** : Découverte de fonctions et identification d'adresses
- **vim avec xxd** : Modification binaire
- **Techniques de conversion little-endian** : Calcul des adresses correctes

## Applications Pratiques

Cette technique est utilisée dans :
- **Exploitation de buffer overflow** : Redirection vers shellcode
- **Bypass de protections** : Contournement des mécanismes de sécurité
- **Analyse de malware** : Compréhension des techniques d'évasion
- **Tests de pénétration** : Exploitation de vulnérabilités binaires

## Considérations Éthiques

- **Usage autorisé uniquement** : Utiliser ces techniques seulement dans des environnements contrôlés
- **Éducation** : But pédagogique pour comprendre les vulnérabilités
- **Responsabilité** : Ne pas utiliser sur des systèmes non autorisés