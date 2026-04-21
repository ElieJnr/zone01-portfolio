# Exercice 07 - Manipulation de Condition avec Valeur Hexadécimale

## Contexte du Projet

Cet exercice du projet "Hole-In-Bin" approfondit les techniques de manipulation de conditions logiques en introduisant une comparaison avec une valeur hexadécimale différente. Cet exercice consolide les concepts de l'exercice 05 tout en présentant une nouvelle constante de validation, développant ainsi la capacité à identifier et manipuler diverses formes de vérifications de sécurité.

## Objectif de l'Exercice

Cet exercice est complété lorsque vous voyez le message "you have modified the target".

## Analyse Technique

### Investigation Initiale

```bash
cat README.txt
# Cet exercice est complété lorsque vous voyez le message "you have modified the target".

./bin
# Le programme demande des entrées mais affiche : "target is 0 :("
```

**Comportement observé** :
- Le programme accepte des entrées utilisateur
- Affiche un message d'échec indiquant que la "target" vaut 0
- Suggère qu'une condition doit être satisfaite pour modifier cette valeur cible

### Localisation du Message de Succès

```bash
objdump -s bin | grep you
# Sortie : 8048588 03000000 01000200 796f7520 68617665  ........you have
```

**Analyse de l'adresse** :
- L'adresse `8048588` contient la structure de données suivie du message
- Séquence hexadécimale : `03 00 00 00 01 00 02 00 79 6f 75 20 68 61 76 65`
- Le string "you have" débute au 9ème octet

**Calcul de l'adresse exacte** :
```
Adresse de base : 0x8048588
Offset vers "you" : +8 octets  
Adresse finale : 0x8048588 + 0x8 = 0x8048590
```

**Détail du calcul hexadécimal** :
```
0x8048588 + 0x8 = ?

Position des unités : 8 + 8 = 16 (0x10 en hexadécimal)
- Écrire 0, reporter 1
Position des seizaines : 8 + 0 + 1(report) = 9
- Devient 'a' car 9 + 1 = 10 = 'a' en hexadécimal

Résultat : 0x8048590
```

### Analyse de la Condition de Comparaison

```bash
objdump -d bin | less
```

**Instruction critique identifiée** :
```assembly
804848f:  83 f8 40          cmp   $0x40,%eax
8048492:  75 0e             jne   80484a2 <vuln+0x4e>
```

**Interprétation détaillée** :
- `cmp $0x40, %eax` : Compare la valeur du registre EAX avec `0x40` (64 en décimal)
- `jne 80484a2` : Saute à l'adresse `80484a2` si les valeurs ne sont **pas** égales
- Si EAX contient exactement `0x40`, l'exécution continue vers le message de succès

**Logique de validation** :
- Le programme attend une valeur spécifique (`0x40`) dans le registre EAX
- Cette valeur représente probablement un "code de succès" ou une "clé de validation"
- Sans cette valeur, le programme affiche le message d'échec

### Constante de Validation Analysée

**Valeur `0x40` - Analyse** :
- **Valeur décimale** : 64
- **Valeur ASCII** : Caractère '@'
- **Contexte possible** : Code de statut, identifiant de niveau, ou clé simple

### Stratégie d'Exploitation

Comme dans l'exercice 05, nous allons inverser la logique de la condition plutôt que de chercher à placer la bonne valeur dans EAX.

**Approche choisie** :
- Modifier l'instruction `jne` (jump if not equal) en `je` (jump if equal)
- Cette inversion fait que le programme affiche le succès quand EAX ≠ 0x40

### Méthode d'Exploitation

1. **Identifier les opcodes cibles** :
   - `jne` (Jump if Not Equal) = opcode `75`
   - `je` (Jump if Equal) = opcode `74`

2. **Localiser la séquence dans le binaire** :
   ```bash
   vim bin
   :%!xxd
   /750e   # Recherche de l'instruction jne avec son paramètre
   ```

3. **Effectuer la modification** :
   Remplacer `75` par `74` pour inverser la logique

4. **Validation et test** :
   ```bash
   :%!xxd -r
   :x!
   ./bin
   # Entrée : something
   # Sortie : you have modified the target
   ```

## Concepts Clés Expliqués

### Évolution des Constantes de Validation
- **Diversité** : Différentes valeurs utilisées (`0xDEADBEEF` vs `0x40`)
- **Simplicité vs Complexité** : `0x40` est plus simple que `0xDEADBEEF`
- **Reconnaissance** : Identification de patterns similaires avec valeurs différentes

### Techniques de Recherche Adaptative
- **Recherche directe** : Utilisation de `/750e` au lieu de rechercher la constante
- **Efficacité** : Ciblage direct de l'instruction à modifier
- **Réduction du risque** : Moins de risques de modifications incorrectes

### Logique de Validation Simple vs Complexe
```assembly
# Exercice 05 (complexe) :
cmp $0xDEADBEEF, %eax   # Constante "magique" reconnaissable

# Exercice 07 (simple) :
cmp $0x40, %eax         # Valeur simple, moins suspecte
```

### Messages d'Erreur Informatifs
- **"target is 0"** : Message explicite sur l'état de la validation
- **Aide au diagnostic** : Facilite la compréhension du mécanisme
- **Contraste** : Différence claire entre échec et succès

## Variations Techniques par Rapport à l'Exercice 05

### Similarités
- **Structure générale** : Même pattern de comparaison/saut
- **Technique d'exploitation** : Inversion de condition identique
- **Outils utilisés** : Même méthodologie d'analyse et modification

### Différences
- **Constante de validation** : `0x40` vs `0xDEADBEEF`
- **Message d'erreur** : Plus informatif sur l'état interne
- **Recherche** : Ciblage direct de l'opcode au lieu de la constante

## Remédiation Avancée

### Protection Contre l'Inversion de Logique
```c
// Technique de validation renforcée
bool validate_target(int value) {
    // Multiple validations avec différentes constantes
    if (value == TARGET_VALUE) {
        if (compute_checksum(value) == EXPECTED_CHECKSUM) {
            if (time_based_validation()) {
                return true;
            }
        }
    }
    return false;
}
```

### Obfuscation de Conditions
- **Calculs dynamiques** : Générer les constantes à l'exécution
- **Conditions multiples** : Chaîner plusieurs validations
- **Logique distribuée** : Répartir la validation sur plusieurs fonctions

### Détection de Modifications
```c
// Vérification d'intégrité du code
void integrity_check() {
    uint32_t expected_hash = COMPUTED_AT_COMPILE_TIME;
    uint32_t current_hash = compute_code_hash();
    if (current_hash != expected_hash) {
        exit_securely();
    }
}
```

### Mesures Anti-Debug
- **Détection de débogueurs** : Vérification de processus de debugging
- **Timing attacks** : Mesure du temps d'exécution anormal
- **Environment checking** : Validation de l'environnement d'exécution

## Outils et Techniques

### Outils Principaux
- **objdump -s** : Localisation de strings et données
- **objdump -d** : Analyse du code assembleur
- **vim + xxd** : Modification binaire précise
- **Calcul d'adresses** : Arithmétique hexadécimale

### Techniques de Recherche
- **Recherche par string** : Localisation du message cible
- **Recherche par opcode** : Ciblage direct des instructions
- **Corrélation** : Liaison entre données et code

## Applications Pratiques

### Scénarios d'Usage
- **Crack de validation** : Contournement de vérifications de licence
- **Bypass de sécurité** : Évitement de contrôles d'accès
- **Debug de logique** : Compréhension de mécanismes de validation
- **Tests de sécurité** : Évaluation de robustesse des vérifications

### Contextes Professionnels
- **Analyse de malware** : Compréhension des mécanismes de protection
- **Reverse engineering** : Analyse de logiciels propriétaires
- **Pentest** : Tests de pénétration d'applications
- **Development** : Compréhension des vulnérabilités pour mieux les éviter

## Points Clés d'Apprentissage

### Compétences Développées
- **Reconnaissance de patterns** : Identification de structures similaires
- **Adaptation technique** : Application de techniques connues à nouveaux contextes
- **Efficacité d'analyse** : Optimisation du processus de recherche et modification
- **Compréhension systémique** : Liaison entre différents composants du binaire

### Progression Pédagogique
- **Consolidation** : Renforcement des techniques de base
- **Variation** : Exposition à différentes implémentations
- **Confiance** : Développement de l'assurance technique
- **Méthodologie** : Affinement de l'approche analytique