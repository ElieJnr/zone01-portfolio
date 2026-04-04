# Projet Éducatif de Ransomware

⚠️ **AVERTISSEMENT CRITIQUE** ⚠️

Ce projet est destiné **UNIQUEMENT À DES FINS ÉDUCATIVES**. Il démontre comment fonctionne un ransomware pour aider les professionnels de la sécurité à comprendre et à se défendre contre de telles menaces.

**NE JAMAIS exécuter ceci sur :**
- Votre machine personnelle
- Des systèmes de production
- Tout système sans autorisation explicite
- Des systèmes contenant des données importantes

**Utiliser uniquement dans :**
- Des machines virtuelles isolées
- Des environnements de laboratoire contrôlés
- Des systèmes isolés sans données précieuses

L'utilisation non autorisée de ce logiciel peut violer des lois, notamment le Computer Fraud and Abuse Act (CFAA) et une législation similaire dans d'autres pays.

---

## Vue d'Ensemble du Projet

Ce projet implémente un système de ransomware basique composé de :

1. **Chiffreur (Encryptor)** - Chiffre les fichiers et affiche une note de rançon
2. **Déchiffreur (Decryptor)** - Déchiffre les fichiers en utilisant le code de chiffrement

Le ransomware utilise le chiffrement AES-256 avec une clé générée aléatoirement. Chaque victime reçoit un code de chiffrement unique requis pour le déchiffrement.

---

## Comment Ça Fonctionne

### Processus de Chiffrement
1. Génère une clé AES de 256 bits et un IV de 128 bits aléatoirement
2. Parcourt le système de fichiers et chiffre les fichiers avec des extensions spécifiques
3. Renomme les fichiers chiffrés avec l'extension `.locked`
4. Crée une note de rançon sur le bureau avec un code de chiffrement unique
5. Le code de chiffrement contient la clé AES + IV (encodé en base64)

**Note** : Pour simplifier l'apprentissage, le code de chiffrement contient directement la clé. Un vrai ransomware chiffrerait cette clé avec RSA.

### Processus de Déchiffrement
1. L'utilisateur fournit le code de chiffrement de la note de rançon
2. Le déchiffreur décode le code de chiffrement (base64)
3. Extrait la clé AES et l'IV des données décodées
4. Utilise la clé AES récupérée pour déchiffrer tous les fichiers `.locked`
5. Restaure les noms de fichiers originaux

---

## Détails Techniques

### Langage de Programmation
- **C++** - Choisi pour le contrôle bas niveau, l'intégration avec l'API Windows et des taux de détection antivirus plus faibles

### Chiffrement
- **Algorithme** : AES-256-CBC
- **Gestion des Clés** : Simplifiée (stockage direct de la clé pour l'éducation)
- **Génération Aléatoire** : Windows CryptGenRandom pour une génération sécurisée

**Note** : Les vrais ransomwares comme WannaCry utilisent RSA-2048 pour chiffrer la clé AES, rendant impossible le déchiffrement sans la clé privée de l'attaquant. Cette version éducative utilise une approche simplifiée où la clé est directement disponible dans le code de chiffrement pour faciliter l'apprentissage et les tests.

### Techniques d'Évasion
1. **Pas de chaînes suspectes** : Les chaînes sont obfusquées/chiffrées
2. **Exécution différée** : Minuteries de sommeil pour échapper à l'analyse en sandbox
3. **Vérifications environnementales** : Détecte les VMs/sandboxes
4. **Empreinte minimale** : Appels API minimaux, pas d'importations suspectes
5. **Obfuscation du code** : Noms de fonctions et obfuscation du flux de contrôle

---

## Structure du Projet

```
malware/
├── README.md                 # Documentation principale (anglais)
├── README_FR.md             # Ce fichier (français)
├── src/
│   ├── encryptor.cpp        # Programme principal de chiffrement ransomware
│   ├── decryptor.cpp        # Outil de déchiffrement
│   ├── crypto_utils.h       # Fonctions d'aide cryptographiques
│   └── crypto_utils.cpp     # Implémentation crypto
├── build/
│   ├── build_encryptor.bat  # Script de compilation Windows pour l'encryptor
│   └── build_decryptor.bat  # Script de compilation Windows pour le decryptor
└── build_linux.sh           # Script de cross-compilation depuis Linux
```

---

## Compilation du Projet

### Prérequis

**Sur Windows :**
1. Installer MinGW-w64 ou Visual Studio avec support C++
2. Installer OpenSSL pour Windows
   - Télécharger depuis : https://slproweb.com/products/Win32OpenSSL.html
   - Ou utiliser vcpkg : `vcpkg install openssl:x64-windows`

**Sur Linux (cross-compilation) :**
```bash
# Installer MinGW-w64
sudo apt-get install mingw-w64  # Ubuntu/Debian
sudo dnf install mingw64-gcc-c++ # Fedora
sudo pacman -S mingw-w64-gcc     # Arch
```

### Compilation

#### Option 1 : Utiliser Visual Studio (Recommandé sur Windows)

```batch
# Ouvrir Developer Command Prompt for VS
cd malware\src

# Compiler l'encryptor
cl /EHsc /O2 /MT encryptor.cpp crypto_utils.cpp /link libcrypto.lib advapi32.lib /OUT:..\build\encryptor.exe

# Compiler le decryptor
cl /EHsc /O2 /MT decryptor.cpp crypto_utils.cpp /link libcrypto.lib advapi32.lib /OUT:..\build\decryptor.exe
```

#### Option 2 : Utiliser MinGW sur Windows

```batch
cd malware\build

# Compiler l'encryptor
build_encryptor.bat

# Compiler le decryptor
build_decryptor.bat
```

#### Option 3 : Cross-compilation depuis Linux

```bash
cd malware

# Rendre le script exécutable
chmod +x build_linux.sh

# Compiler
./build_linux.sh
```

---

## Utilisation

### Étape 1 : Configurer l'Environnement de Test

1. Créer une VM Windows (Windows 10/11)
2. Prendre un snapshot avant les tests
3. Créer des fichiers de test à divers emplacements
4. Copier `encryptor.exe` dans la VM
5. **Garder `decryptor.exe` en dehors de la VM**

### Étape 2 : Exécuter l'Encryptor (Dans la VM Uniquement)

```batch
# Exécuter l'encryptor
encryptor.exe
```

Le programme va :
- Chiffrer les fichiers dans Documents, Bureau, Images, Téléchargements
- Ajouter l'extension `.locked` aux fichiers chiffrés
- Créer `RANSOM_NOTE.txt` sur le bureau

### Étape 3 : Déchiffrer les Fichiers

```batch
# Copier decryptor.exe dans le système infecté
# Exécuter avec le code de chiffrement de la note de rançon
decryptor.exe <CODE_CHIFFREMENT>
```

Exemple :
```batch
decryptor.exe SGVsbG8gV29ybGQgRW5jcnlwdGlvbiBDb2Rl...
```

---

## Extensions de Fichiers Ciblées

Le ransomware cible les fichiers de documents et médias courants :

- Documents : `.txt`, `.doc`, `.docx`, `.pdf`, `.xls`, `.xlsx`, `.ppt`, `.pptx`
- Images : `.jpg`, `.jpeg`, `.png`, `.gif`, `.bmp`, `.svg`
- Vidéos : `.mp4`, `.avi`, `.mkv`, `.mov`
- Archives : `.zip`, `.rar`, `.7z`
- Code : `.cpp`, `.h`, `.py`, `.js`, `.html`, `.css`
- Autres : `.sql`, `.xml`, `.json`

---

## Analyse de l'Évasion

### Pourquoi Il Échappe à la Détection

1. **APIs légitimes** : Utilise l'API Windows CryptoAPI et les APIs de fichiers standard
2. **Pas de chaînes malveillantes** : Évite les mots-clés comme "ransom", "bitcoin", etc.
3. **Pas d'activité réseau** : Fonctionne complètement hors ligne
4. **Taille de code réduite** : Empreinte minimale réduit la détection par signature
5. **Gestion de l'entropie** : N'augmente pas drastiquement l'entropie système en une fois
6. **Attaques temporelles** : Retarde l'exécution pour échapper aux timeouts de sandbox
7. **Pas de persistance** : Ne modifie pas le registre ou ne crée pas de tâches planifiées

### Défis de Détection

- L'analyse statique est plus difficile en raison de l'obfuscation du code
- L'analyse comportementale peut signaler les modèles de modification de fichiers
- Les solutions EDR modernes peuvent encore détecter le chiffrement massif de fichiers
- Les moteurs heuristiques peuvent signaler les opérations de chiffrement

### ⚠️ IMPORTANT : Ne PAS Utiliser VirusTotal

**Ne téléchargez JAMAIS ce projet sur VirusTotal ou des services similaires !**

**Raisons** :
- VirusTotal partage tous les échantillons avec les éditeurs d'antivirus
- Votre fichier sera immédiatement ajouté aux bases de signatures
- Cela rend le projet inutile pour l'apprentissage de l'évasion
- Les métadonnées peuvent vous identifier

**Alternative** : Testez localement avec Windows Defender et quelques AV gratuits dans des VMs isolées

---

## Mécanismes de Défense

Comprendre ce malware aide à implémenter des défenses :

1. **Sauvegardes** : Les sauvegardes régulières hors ligne sont la meilleure défense
2. **Surveillance des fichiers** : Surveiller les modifications rapides de fichiers
3. **Analyse comportementale** : Détecter les modèles de chiffrement massif de fichiers
4. **Liste blanche d'applications** : Empêcher les exécutables non autorisés
5. **Segmentation réseau** : Limiter les mouvements latéraux
6. **Formation des utilisateurs** : Éviter les pièces jointes d'e-mails suspectes
7. **Protection des endpoints** : Utiliser des solutions EDR avec analyse comportementale

---

## Avis Légal

Ce logiciel est fourni à des fins éducatives et de recherche uniquement. Les auteurs et contributeurs :

- Ne sont pas responsables de toute utilisation abusive ou dommage causé par ce logiciel
- N'encouragent ni ne cautionnent les activités illégales
- Recommandent d'utiliser ceci uniquement dans des environnements autorisés et contrôlés
- Conseillent de suivre toutes les lois et réglementations applicables

**L'accès non autorisé aux systèmes informatiques est illégal et contraire à l'éthique.**

---

## Objectifs d'Apprentissage

Après avoir complété ce projet, vous devriez comprendre :

1. Comment les ransomwares chiffrent les fichiers
2. La gestion des clés dans les opérations de ransomware
3. Pourquoi les sauvegardes sont essentielles pour la défense contre les ransomwares
4. Comment les malwares échappent à la détection antivirus
5. L'importance de l'analyse comportementale en sécurité
6. Les APIs du système de fichiers Windows et de cryptographie
7. Les défis de l'analyse de malware

---

## Références

- [Documentation Windows CryptoAPI](https://docs.microsoft.com/en-us/windows/win32/api/bcrypt/)
- [Gestion des Fichiers Windows](https://docs.microsoft.com/en-us/windows/win32/fileio/file-management-functions)
- [Documentation OpenSSL](https://www.openssl.org/docs/)
- [Analyse WannaCry](https://www.fireeye.com/blog/threat-research/2017/05/wannacry-malware-profile.html)
- [Guide de Défense contre les Ransomwares](https://www.cisa.gov/stopransomware)

---

## Historique des Versions

- **v1.0** - Version éducative initiale
  - Chiffrement AES-256 de base
  - Gestion des clés simplifiée
  - Génération de note de rançon
  - Outil de déchiffrement

---

## Remerciements

Ce projet s'inspire de familles de ransomwares réelles (WannaCry, Petya, etc.) mais simplifié à des fins éducatives. Il n'inclut pas :

- Propagation réseau (capacités de ver)
- Mécanismes de persistance
- Communication de commande et contrôle
- Traitement des paiements
- Techniques anti-analyse avancées

Ces omissions le rendent plus sûr pour un usage éducatif tout en démontrant les concepts de base.

---

## Documentation Complémentaire

- **TESTING_GUIDE.md** - Procédures de test pas à pas
- **TECHNICAL_ANALYSIS.md** - Analyse technique approfondie
- **EVASION_TECHNIQUES.md** - Stratégies d'évasion antivirus
- **QUICK_REFERENCE.md** - Guide de référence rapide
- **ERREURS_ET_CORRECTIONS.md** - Erreurs communes et solutions
- **AUDIT_CHECKLIST.md** - Liste de vérification pour l'audit

---

**Rappelez-vous : Avec un grand pouvoir vient une grande responsabilité. Utilisez ces connaissances pour protéger, pas pour nuire.**
