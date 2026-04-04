# Exercice 04 - Modification de Point d'Entrée (Répétition)

## Contexte du Projet

Cet exercice du projet "Hole-In-Bin" renforce les concepts appris dans l'exercice 03 en présentant un scénario similaire mais avec des adresses différentes. Cette répétition est importante pour consolider la compréhension des techniques de redirection du flux de contrôle et développer une approche méthodique pour résoudre ce type de défis.

## Objectif de l'Exercice

Cet exercice est complété lorsque vous voyez le message "code flow successfully changed".

## Analyse Technique

### Investigation Initiale

```bash
cat README.txt
# Cet exercice est complété lorsque vous voyez le message "code flow successfully changed".

./bin 
# Le programme attend une entrée mais ne produit aucune sortie
```

Similaire à l'ex03, le programme accepte des entrées mais n'exécute pas le chemin de succès.

### Analyse des Fonctions

```bash
objdump -d bin | less
```

**Fonctions découvertes** :
- `08048424 <win>` : Contient le message de succès (non appelée)
- `08048438 <main>` : Le point d'entrée principal

Cette structure suit le même modèle que l'ex03 - il y a une fonction `win` qui contient la sortie désirée mais qui n'est pas appelée depuis le flux d'exécution normal.

**Reconnaissance de motifs** :
- **Motif récurrent** : Fonction `win` non utilisée
- **Technique similaire** : Même approche que l'exercice précédent
- **Adaptabilité** : Application de la même méthodologie avec des adresses différentes

### Stratégie d'Exploitation

Rediriger l'exécution du programme en changeant le point d'entrée de `main` vers `win`.

**Processus de reconnaissance** :
1. Identifier la structure similaire à l'exercice précédent
2. Localiser les adresses des fonctions pertinentes
3. Appliquer la même technique de modification

### Méthode d'Exploitation

1. **Identifier les adresses cibles** :
   - Point d'entrée actuel : `0x08048438` (main)
   - Fonction cible : `0x08048424` (win)

2. **Convertir au format little-endian** :
   - Adresse main : `0x08048438` → `38 84 04 08`
   - Adresse win : `0x08048424` → `24 84 04 08`

3. **Ouvrir le binaire dans un éditeur hexadécimal** :
   ```bash
   vim bin
   :%!xxd
   ```

4. **Localiser et remplacer le point d'entrée** :
   ```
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

### Reconnaissance de Motifs d'Exploitation
- **Similarité** : Identifier des structures récurrentes dans différents binaires
- **Réutilisation** : Appliquer des techniques éprouvées à de nouveaux défis
- **Méthodologie** : Développer une approche systématique pour l'analyse

### Consolidation des Compétences
- **Répétition** : Renforcement des techniques par la pratique
- **Confiance** : Développement de l'assurance dans l'application des méthodes
- **Vitesse** : Amélioration de l'efficacité d'analyse et d'exploitation

### Détection de Fonctions Cachées
- **Analyse systématique** : Recherche de fonctions non référencées
- **Code mort** : Identification de fonctionnalités inutilisées
- **Potentiel d'exploitation** : Évaluation de l'utilité des fonctions cachées

### Modification Binaire Précise
- **Localisation exacte** : Identification précise des octets à modifier
- **Validation** : Vérification des modifications avant application
- **Cohérence** : Maintien de la structure binaire pendant la modification

## Remédiation

### Élimination du Code Mort
- **Compilation optimisée** : Utiliser des flags de compilation pour éliminer le code inutilisé
- **Analyse statique** : Identifier et supprimer les fonctions non référencées
- **Minimisation** : Réduire la surface d'attaque en supprimant le code superflu

### Protection Avancée
- **Validation du point d'entrée** : Vérifier l'intégrité du point d'entrée au démarrage
- **Checksums multiples** : Implémenter plusieurs niveaux de vérification d'intégrité
- **Obfuscation structurelle** : Masquer la structure réelle des fonctions

### Mesures de Détection
- **Monitoring des modifications** : Surveiller les changements de fichiers binaires
- **Signatures comportementales** : Détecter les comportements anormaux
- **Journalisation** : Enregistrer les tentatives d'accès aux fonctions sensibles

## Outils Utilisés

- **objdump** : Analyse de fonctions et découverte d'adresses
- **vim avec xxd** : Modification binaire
- **Reconnaissance de motifs** : Application d'expériences précédentes

## Progression Pédagogique

### Compétences Développées
- **Reconnaissance rapide** : Identification des structures similaires
- **Application méthodique** : Utilisation systématique des techniques apprises
- **Adaptabilité** : Ajustement des méthodes à différents contextes

### Préparation aux Défis Avancés
- **Base solide** : Consolidation des concepts fondamentaux
- **Confiance technique** : Assurance dans l'utilisation des outils
- **Pensée analytique** : Développement d'une approche structurée

## Applications Pratiques

Cette répétition prépare à :
- **Analyse de malware** : Identification rapide de fonctions cachées
- **Reverse engineering** : Application efficace des techniques de modification
- **Tests de sécurité** : Évaluation systématique des vulnérabilités binaires
- **Développement sécurisé** : Compréhension des risques de code mort