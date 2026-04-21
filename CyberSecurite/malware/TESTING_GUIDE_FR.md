# Guide de Test - Ransomware Éducatif

Ce guide fournit des instructions pas à pas pour tester en toute sécurité le ransomware éducatif dans un environnement contrôlé.

## Prérequis

### Matériel Requis
- Machine hôte avec support de virtualisation (Intel VT-x ou AMD-V)
- Minimum 8 Go de RAM sur l'hôte (16 Go recommandé)
- 50 Go d'espace disque libre

### Logiciel Requis
- Hyperviseur (VirtualBox, VMware Workstation, ou Hyper-V)
- ISO Windows 10/11 pour VM
- MinGW-w64 ou Visual Studio (pour la compilation)

## Instructions de Configuration

### Étape 1 : Préparer le Système Hôte

1. **Cloner ou télécharger le projet**
   ```bash
   git clone <url-du-dépôt>
   cd malware
   ```

2. **Examiner le code**
   - Lire tous les fichiers sources
   - Comprendre ce que fait chaque composant
   - Vérifier qu'il n'y a pas d'ajouts suspects

3. **Compiler les programmes** (sur Windows ou dans une VM Windows)
   ```batch
   cd build
   build_all.bat
   ```

### Étape 2 : Créer la Machine Virtuelle de Test

1. **Créer une nouvelle VM**
   - OS : Windows 10 ou Windows 11
   - RAM : 4 Go minimum
   - Disque : 40 Go dynamique
   - Réseau : Host-only ou NAT (isolé)

2. **Installer Windows**
   - Installation complète et fraîche
   - **NE PAS activer** (utiliser version d'évaluation/essai)
   - Ignorer Windows Update (tester sur système vulnérable)
   - Créer un compte utilisateur de test

3. **Configurer la VM pour les tests**
   ```powershell
   # Désactiver Windows Defender (pour les tests uniquement !)
   Set-MpPreference -DisableRealtimeMonitoring $true
   
   # Désactiver UAC
   reg ADD HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\System /v EnableLUA /t REG_DWORD /d 0 /f
   
   # Redémarrer
   Restart-Computer
   ```

4. **Prendre un snapshot propre**
   - Nom : "État Propre"
   - Cela permet de restaurer rapidement

### Étape 3 : Préparer les Données de Test

1. **Créer des fichiers de test**
   ```powershell
   # Créer des répertoires de test
   mkdir C:\TestData
   mkdir C:\Users\$env:USERNAME\Documents\TestDocs
   mkdir C:\Users\$env:USERNAME\Desktop\TestFiles
   
   # Créer des fichiers de test
   1..50 | ForEach-Object {
       "Test content $_" | Out-File "C:\TestData\test$_.txt"
       "Document $_" | Out-File "C:\Users\$env:USERNAME\Documents\TestDocs\doc$_.txt"
   }
   
   # Créer de faux fichiers importants
   "Confidential data" | Out-File "C:\Users\$env:USERNAME\Documents\passwords.txt"
   "Important" | Out-File "C:\Users\$env:USERNAME\Desktop\important.docx"
   ```

2. **Vérifier les données de test**
   ```powershell
   # Compter les fichiers
   (Get-ChildItem -Path C:\TestData -Recurse -File).Count
   (Get-ChildItem -Path $HOME\Documents -Recurse -File).Count
   ```

3. **Prendre un snapshot**
   - Nom : "Avec Données de Test"

### Étape 4 : Déployer et Tester l'Encryptor

1. **Transférer l'encryptor dans la VM**
   - Utiliser un dossier partagé
   - Ou passage USB
   - **NE PAS utiliser de partages réseau** (pour éviter la propagation)

2. **Exécuter l'encryptor**
   ```batch
   cd C:\Temp
   encryptor.exe
   ```

3. **Surveiller le processus de chiffrement**
   - Regarder la sortie console
   - Observer les changements de fichiers
   - Vérifier l'utilisation du CPU
   - Surveiller les E/S disque

4. **Vérifier le chiffrement**
   ```powershell
   # Vérifier les fichiers chiffrés
   Get-ChildItem -Path C:\TestData -Recurse -File | Where-Object {$_.Extension -eq ".locked"}
   
   # Vérifier la note de rançon
   Get-Content "$HOME\Desktop\RANSOM_NOTE.txt"
   ```

5. **Sauvegarder le code de chiffrement**
   - Copier depuis RANSOM_NOTE.txt
   - Stocker en sécurité en dehors de la VM

### Étape 5 : Tester le Decryptor

1. **Transférer le decryptor dans la VM**
   - Copier decryptor.exe dans la VM
   - Vérifier que le code de chiffrement est disponible

2. **Exécuter le decryptor**
   ```batch
   cd C:\Temp
   decryptor.exe "VOTRE_CODE_CHIFFREMENT_ICI"
   ```

3. **Vérifier le déchiffrement**
   ```powershell
   # Vérifier les fichiers restaurés
   Get-ChildItem -Path C:\TestData -Recurse -File
   
   # Vérifier l'intégrité du contenu
   Get-Content C:\TestData\test1.txt
   ```

4. **Valider la récupération**
   - Tous les fichiers .locked doivent avoir disparu
   - Les fichiers originaux doivent être restaurés
   - La note de rançon doit être supprimée

### Étape 6 : Restaurer et Répéter

1. **Restaurer au snapshot**
   - Revenir à "Avec Données de Test"
   - Tester différents scénarios

2. **Tester des variations**
   - Différents types de fichiers
   - Gros fichiers (>10 Mo)
   - Nombreux petits fichiers
   - Lecteurs réseau (si sûr)

## Scénarios de Test

### Scénario 1 : Chiffrement/Déchiffrement Basique
- **Objectif** : Vérifier la fonctionnalité de base
- **Fichiers** : 50-100 petits fichiers texte
- **Attendu** : Tous les fichiers chiffrés et récupérés

### Scénario 2 : Types de Fichiers Mixtes
- **Objectif** : Tester diverses extensions
- **Fichiers** : .txt, .docx, .pdf, .jpg, .mp4
- **Attendu** : Tous les types ciblés chiffrés

### Scénario 3 : Gros Fichiers
- **Objectif** : Tester avec de gros fichiers
- **Fichiers** : Vidéos, ISOs (>100 Mo)
- **Attendu** : Peut ignorer ou prendre du temps

### Scénario 4 : Chiffrement Interrompu
- **Objectif** : Tester la gestion des erreurs
- **Action** : Tuer le processus pendant le chiffrement
- **Attendu** : Chiffrement partiel, le decryptor fonctionne toujours

### Scénario 5 : Mauvais Code de Déchiffrement
- **Objectif** : Tester la gestion des erreurs
- **Action** : Utiliser un code invalide
- **Attendu** : Échec gracieux, fichiers inchangés

### Scénario 6 : Pas de Fichiers Chiffrés
- **Objectif** : Tester le decryptor avec système propre
- **Action** : Exécuter le decryptor sur VM propre
- **Attendu** : Message aucun fichier trouvé

## Surveillance et Analyse

### Surveillance des Performances

```powershell
# Surveiller le CPU et la mémoire pendant le chiffrement
while($true) {
    Get-Process encryptor | Select-Object CPU, WorkingSet
    Start-Sleep -Seconds 5
}
```

### Changements du Système de Fichiers

```powershell
# Avant le chiffrement
$before = Get-ChildItem -Path C:\TestData -Recurse -File

# Après le chiffrement
$after = Get-ChildItem -Path C:\TestData -Recurse -File

# Comparer
Compare-Object $before $after -Property Name, Length
```

### Activité Réseau

```powershell
# Surveiller les connexions réseau (ne devrait y en avoir aucune !)
Get-NetTCPConnection | Where-Object {$_.State -eq "Established"}
```

## Liste de Vérification de Sécurité

Avant chaque test :

- [ ] La VM est isolée (pas de réseau ou host-only)
- [ ] L'hôte a des sauvegardes
- [ ] Un snapshot de VM existe
- [ ] Données de test uniquement (pas de vraies données)
- [ ] Le decryptor est sauvegardé en dehors de la VM
- [ ] Le code de chiffrement sera sauvegardé
- [ ] Windows Defender est désactivé (pour le test)
- [ ] Pas de dossiers partagés avec l'hôte
- [ ] Pas de systèmes de production à proximité

## Dépannage

### L'Encryptor Ne S'Exécute Pas
- Vérifier que Windows Defender est désactivé
- Vérifier que l'UAC est désactivé
- Exécuter en tant qu'Administrateur
- Vérifier les permissions de fichiers

### Le Chiffrement Échoue
- Vérifier que les fichiers ne sont pas utilisés
- Vérifier l'espace disque
- Examiner les erreurs console
- Vérifier les permissions de fichiers

### Le Déchiffrement Échoue
- Vérifier que le code de chiffrement est correct
- Vérifier que les fichiers .locked existent
- S'assurer de permissions suffisantes
- Examiner les messages d'erreur

### Les Fichiers Ne Sont Pas Chiffrés
- Vérifier les extensions cibles
- Vérifier que les chemins sont scannés
- Rechercher des erreurs de permission
- Vérifier si les fichiers sont trop gros

## Nettoyage

Après les tests :

1. **Supprimer la VM**
   - Supprimer complètement la VM
   - Supprimer tous les snapshots
   - Effacer de manière sécurisée les fichiers disque

2. **Supprimer les exécutables**
   ```bash
   # Sur l'hôte
   rm -rf build/bin/*.exe
   ```

3. **Examiner les journaux**
   - Vérifier ce qui a été appris
   - Documenter les résultats
   - Noter tout problème

## Résultats Attendus

### Indicateurs de Test Réussi
- ✅ Fichiers chiffrés avec extension .locked
- ✅ Fichiers originaux supprimés
- ✅ Note de rançon créée sur le bureau
- ✅ Code de chiffrement généré
- ✅ Le decryptor restaure tous les fichiers
- ✅ Intégrité du contenu maintenue
- ✅ Pas d'activité réseau
- ✅ Pas de crash système

### Indicateurs d'Échec
- ❌ Fichiers non chiffrés
- ❌ Fichiers originaux toujours présents
- ❌ Le déchiffrement échoue
- ❌ Corruption de fichiers
- ❌ Instabilité du système
- ❌ Activité réseau inattendue

## Tests Avancés

### Tests de Détection AV

**ATTENTION** : Tester contre un AV nécessite de la prudence !

1. **Scan initial**
   ```powershell
   # Avec Windows Defender activé
   Start-MpScan -ScanType QuickScan
   ```

2. **Copier l'exécutable**
   ```powershell
   Copy-Item encryptor.exe -Destination $env:TEMP
   ```

3. **Surveiller la détection**
   ```powershell
   Get-MpThreatDetection
   ```

### Analyse en Sandbox

Tester dans des sandboxes :
- Windows Sandbox
- Cuckoo Sandbox
- Any.run (en ligne)
- Joe Sandbox (en ligne)

**Note** : Ne jamais télécharger sur des services publics !

## Documentation

Tout enregistrer :
- Captures d'écran de chaque étape
- Sortie console
- Messages d'erreur
- Informations de timing
- Résultats de détection

## Conclusion

Cette méthodologie de test assure :
- Évaluation sécurisée
- Compréhension complète
- Documentation appropriée
- Pas de perte de données
- Pas de risques de sécurité

**N'oubliez pas : Toujours tester en isolation !**
