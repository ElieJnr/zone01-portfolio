# Référence Rapide - Ransomware Éducatif

## ⚠️ AVERTISSEMENTS CRITIQUES ⚠️

```
🚨 UTILISER UNIQUEMENT DANS DES MACHINES VIRTUELLES ISOLÉES
🚨 JAMAIS SUR DES SYSTÈMES DE PRODUCTION
🚨 GARDER DES SAUVEGARDES DE TOUT
🚨 COMPRENDRE LE CODE AVANT L'EXÉCUTION
🚨 UTILISATION LÉGALE UNIQUEMENT - ENVIRONNEMENTS AUTORISÉS
```

## Démarrage Rapide

### 1. Compiler (sur Windows)
```batch
cd malware\build
build_all.bat
```

### 2. Configuration de Test
```
1. Créer une VM Windows
2. Désactiver Windows Defender
3. Créer des fichiers de test
4. Prendre un snapshot
```

### 3. Exécuter l'Encryptor
```batch
encryptor.exe
# Taper "YES" pour confirmer
# Sauvegarder le code de chiffrement depuis RANSOM_NOTE.txt
```

### 4. Exécuter le Decryptor
```batch
decryptor.exe <CODE_CHIFFREMENT>
```

## Structure des Fichiers

```
malware/
├── README.md                    # Documentation principale (EN)
├── README_FR.md                 # Documentation principale (FR)
├── TESTING_GUIDE_FR.md         # Guide de test (FR)
├── QUICK_REFERENCE_FR.md       # Ce fichier
├── ERREURS_ET_CORRECTIONS.md   # Erreurs et solutions
├── src/
│   ├── crypto_utils.h          # Headers crypto & utilitaires
│   ├── crypto_utils.cpp        # Implémentation crypto
│   ├── encryptor.cpp           # Ransomware principal
│   └── decryptor.cpp           # Outil de récupération
└── build/
    ├── build_all.bat           # Compiler tout
    ├── build_encryptor.bat     # Compiler encryptor seulement
    └── build_decryptor.bat     # Compiler decryptor seulement
```

## Fonctionnalités Clés

### Encryptor
- ✅ Chiffrement AES-256-CBC
- ✅ Génération de clé aléatoire
- ✅ Scan récursif des répertoires
- ✅ Support de plusieurs types de fichiers
- ✅ Génération de note de rançon
- ✅ Détection anti-VM
- ✅ Obfuscation de chaînes

### Decryptor
- ✅ Parsing de code Base64
- ✅ Déchiffrement AES-256-CBC
- ✅ Restauration de fichiers
- ✅ Nettoyage de note de rançon
- ✅ Gestion des erreurs

## Types de Fichiers Ciblés

```
Documents: .txt .doc .docx .pdf .xls .xlsx .ppt .pptx
Images:    .jpg .jpeg .png .gif .bmp .svg
Vidéos:    .mp4 .avi .mkv .mov
Archives:  .zip .rar .7z
Code:      .cpp .h .py .js .html .css
Données:   .sql .xml .json
```

## Référence des Commandes

### PowerShell (Configuration de Test)

```powershell
# Désactiver Windows Defender (VM uniquement !)
Set-MpPreference -DisableRealtimeMonitoring $true

# Créer des fichiers de test
1..50 | ForEach-Object {
    "Test content $_" | Out-File "C:\TestData\test$_.txt"
}

# Vérifier les fichiers chiffrés
Get-ChildItem -Recurse -File | Where {$_.Extension -eq ".locked"}

# Compter les fichiers
(Get-ChildItem -Recurse -File).Count

# Restaurer la VM
# Utiliser la fonctionnalité snapshot de l'hyperviseur
```

### Commandes de Compilation

```batch
REM Compiler les deux programmes
cd build
build_all.bat

REM Compiler individuellement
build_encryptor.bat
build_decryptor.bat

REM Compilation manuelle (MinGW)
g++ -O2 -s -static -std=c++11 ^
    ..\src\encryptor.cpp ..\src\crypto_utils.cpp ^
    -o bin\encryptor.exe ^
    -ladvapi32 -lcrypt32 -lshlwapi -lshell32
```

### Compilation depuis Linux

```bash
# Rendre le script exécutable
chmod +x build_linux.sh

# Compiler
./build_linux.sh
```

## Format du Code de Chiffrement

```
Format: Chaîne encodée en Base64
Longueur: ~64 caractères
Contenu: Clé AES 32 octets + IV 16 octets
Exemple: SGVsbG8gV29ybGQgRW5jcnlwdGlvbiBDb2RlTWFnaWNLZXlBbmRJVlZhbHVlcw==
```

## Problèmes Courants

### Problème : Ne Compile Pas
```
Solution:
1. Installer MinGW-w64
2. Ajouter au PATH
3. Vérifier: g++ --version
```

### Problème : Ne S'Exécute Pas
```
Solution:
1. Désactiver Windows Defender
2. Désactiver l'UAC
3. Exécuter en Administrateur
4. Vérifier les permissions de fichiers
```

### Problème : Fichiers Non Chiffrés
```
Solution:
1. Vérifier les extensions cibles
2. Vérifier les chemins des répertoires
3. Rechercher des erreurs de permission
4. Examiner la sortie console
```

### Problème : Le Déchiffrement Échoue
```
Solution:
1. Vérifier que le code de chiffrement est correct
2. Vérifier que les fichiers .locked existent
3. S'assurer que le code est complet (pas de troncature)
4. Examiner les messages d'erreur
```

## Liste de Vérification de Sécurité

Avant l'exécution :
- [ ] Exécuter dans une VM ?
- [ ] VM isolée (pas de réseau) ?
- [ ] Snapshot pris ?
- [ ] Données de test uniquement ?
- [ ] Decryptor sauvegardé ?
- [ ] Prêt à sauvegarder le code de chiffrement ?
- [ ] Windows Defender désactivé ?
- [ ] Pas de dossiers partagés ?
- [ ] Pas de systèmes de production à proximité ?

## Récupération d'Urgence

Si quelque chose tourne mal :

```
1. NE PANIQUEZ PAS
2. Restaurer le snapshot de la VM
3. Si pas de snapshot :
   a. Sauvegarder le code de chiffrement
   b. Exécuter le decryptor
   c. Si le decryptor échoue, vérifier le code
4. Si tout échoue :
   - Restaurer depuis la sauvegarde
   - Reconstruire la VM
```

## Parcours d'Apprentissage

### Débutant
1. Lire README_FR.md
2. Examiner le code source
3. Comprendre crypto_utils.cpp
4. Compiler les programmes
5. Tester dans une VM sûre

### Intermédiaire
1. Lire TECHNICAL_ANALYSIS.md
2. Analyser le flux de chiffrement
3. Tester différents scénarios
4. Modifier les extensions cibles
5. Ajouter de la journalisation

### Avancé
1. Lire EVASION_TECHNIQUES.md
2. Implémenter une évasion supplémentaire
3. Tester contre un logiciel AV
4. Analyser avec un débogueur
5. Étudier de vrais ransomwares

## Meilleures Pratiques

### Tests
```
✅ Toujours utiliser des snapshots
✅ Tester d'abord avec de petits ensembles de fichiers
✅ Vérifier le déchiffrement avant les grands tests
✅ Garder des notes détaillées
✅ Tout documenter
```

### Sécurité
```
✅ Ne jamais tester sur de vraies données
✅ Garder les VMs isolées
✅ Utiliser des réseaux isolés (air-gapped)
✅ Suppression sécurisée des exécutables
✅ Pas de distribution publique
```

### Apprentissage
```
✅ Comprendre chaque ligne de code
✅ Comparer avec de vrais ransomwares
✅ Rechercher les mécanismes de défense
✅ Pratiquer la réponse aux incidents
✅ Partager les connaissances de manière éthique
```

## Ressources

### Documentation
- README_FR.md - Vue d'ensemble complète du projet
- TESTING_GUIDE_FR.md - Tests pas à pas
- TECHNICAL_ANALYSIS.md - Analyse approfondie (EN)
- EVASION_TECHNIQUES.md - Contournement AV (EN)
- ERREURS_ET_CORRECTIONS.md - Erreurs communes

### Ressources Externes
- [Microsoft CryptoAPI](https://docs.microsoft.com/en-us/windows/win32/api/bcrypt/)
- [Windows File I/O](https://docs.microsoft.com/en-us/windows/win32/fileio/)
- [MITRE ATT&CK](https://attack.mitre.org/)
- [VirusTotal](https://www.virustotal.com/)

### Outils
- MinGW-w64 pour la compilation
- VirtualBox/VMware pour les VMs
- Windows Defender pour les tests
- Process Monitor pour l'analyse

## Dépannage - Correctifs Rapides

| Problème | Correctif Rapide |
|---------|------------------|
| Ne compile pas | Installer MinGW, vérifier PATH |
| Ne s'exécute pas | Désactiver AV, exécuter en admin |
| Pas de fichiers chiffrés | Vérifier permissions, chemins |
| Déchiffrement échoue | Vérifier code, fichiers .locked |
| VM plante | Restaurer snapshot |
| CPU élevé | Normal pendant le chiffrement |
| Manque d'espace disque | Libérer de l'espace ou ignorer gros fichiers |

## Obtenir de l'Aide

Si vous rencontrez des problèmes :

1. **Consulter la documentation**
   - README_FR.md pour la vue d'ensemble
   - TESTING_GUIDE_FR.md pour les procédures
   - TECHNICAL_ANALYSIS.md pour les détails
   - ERREURS_ET_CORRECTIONS.md pour les solutions

2. **Examiner le code**
   - Rechercher les messages d'erreur
   - Vérifier la sortie console
   - Vérifier les chemins de fichiers

3. **Tester systématiquement**
   - Commencer avec un petit ensemble de fichiers
   - Vérifier chaque étape
   - Utiliser les snapshots libéralement

## Avis Légal

```
⚖️ Ce logiciel est UNIQUEMENT À DES FINS ÉDUCATIVES.

Vous devez :
- Avoir une autorisation explicite
- Utiliser dans des environnements contrôlés
- Suivre toutes les lois applicables
- Ne nuire à aucun système
- Ne pas distribuer malicieusement

L'utilisation non autorisée est ILLÉGALE et CONTRAIRE À L'ÉTHIQUE.
```

## Résumé des Commandes Rapides

```batch
REM Compiler
cd malware\build
build_all.bat

REM Configuration de Test (PowerShell)
Set-MpPreference -DisableRealtimeMonitoring $true
mkdir C:\TestData
1..50 | % { "Test $_" | Out-File "C:\TestData\test$_.txt" }

REM Exécuter
cd C:\Temp
encryptor.exe
REM Sauvegarder le code de chiffrement !

REM Déchiffrer
decryptor.exe <CODE>

REM Nettoyage
Get-ChildItem -Recurse *.locked | Remove-Item
```

## Rappelez-vous

```
🎓 Objectif : ÉDUCATION
🔒 Lieu : VMs ISOLÉES UNIQUEMENT
💾 Sauvegarde : TOUJOURS
⚠️ Précaution : EXTRÊME
🎯 But : APPRENDRE À DÉFENDRE
```

---

**Restez éthique. Restez légal. Restez en sécurité.**
