# 🛡️ mal-track

> "Même le lion doit se défendre contre les mouches"

## 📌 Description

**mal-track** est un outil éducatif développé dans le cadre d’un projet de cybersécurité.  
Il permet d’analyser, détecter et éradiquer un **malware** présent sur une machine virtuelle **Windows 7**.

Ce programme :
- Met fin au processus malveillant,
- Supprime le fichier du malware du système,
- Retire son exécution automatique au démarrage,
- Affiche l’adresse IP de l’attaquant à l’origine de l’infection.

> ⚠️ Ce projet est uniquement à but éducatif et doit être utilisé dans un environnement de test.

---

## 🧰 Technologies utilisées

- **Système** : Windows 7 (machine virtuelle)
- **Langage** : PowerShell / Python  
> *(Tu peux modifier ici selon ton choix final)*
- **Outils Windows intégrés** :
  - `taskkill` (pour tuer un processus)
  - `reg delete` (pour supprimer une clé de registre de démarrage)
  - `netstat` ou `Get-NetTCPConnection` (pour voir les connexions réseau)
  - `del` (pour supprimer un fichier)

---

## 🚀 Utilisation

### 1. Cloner le dépôt

```bash
git clone https://learn.zone01dakar.sn/git/ediallo/mal-track.git
cd mal-track
```

### 2. Lancer le programme

- Ouvrir l’invite de commandes (cmd) ou PowerShell **en tant qu’administrateur**
- Exécuter le script :

```bash
powershell -ExecutionPolicy Bypass -File .\mal_track.ps1
```

ou

```bash
python mal_track.py
```

> Adapte selon le fichier que tu développes

### 3. Exemple de sortie

```bash
[+] Malware détecté : "rat.exe"
[+] Processus terminé avec succès.
[+] Clé de registre supprimée de la zone de démarrage.
[+] Fichier supprimé : C:\Users\Public\rat.exe
[+] Adresse IP suspecte détectée : 192.168.56.104
```

---

## 🧪 Exemple de malware ciblé

- [Win32/Fynloski (Microsoft)](https://www.microsoft.com/en-us/wdsi/threats/malware-encyclopedia-description?Name=Win32%2fFynloski)

---

## 📂 Contenu du dépôt

```
mal-track/
│
├── mal_track.ps1          # Script PowerShell principal (si utilisé)
├── mal_track.py           # Script Python principal (optionnel)
├── README.md              # Ce fichier
└── /screenshots           # Captures d’écran (facultatif)
```

---

## 🛑 Avertissement légal

Ce projet est réalisé **uniquement à des fins pédagogiques**.  
**Ne l’exécutez jamais sur une machine réelle en production.**  
**Toute utilisation en dehors de votre laboratoire virtuel sans autorisation est illégale.**

---

## 👤 Auteur

[@masamba](https://learn.zone01dakar.sn/git/masamba)
