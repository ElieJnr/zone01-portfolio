# 🔐 Projet : Contournement basique d’Antivirus

## 📌 Objectif
Ce projet a pour but d’expérimenter certaines techniques simples utilisées pour contourner les antivirus, dans un **cadre éducatif et en laboratoire uniquement**.  
Le programme Windows développé en C permet de :
- Chiffrer un autre programme exécutable.
- Augmenter artificiellement sa taille de **+101 Mo**.
- Incrémenter un entier jusqu’à **100001**.
- Vérifier le temps système et effectuer une **pause de 101 secondes** avant de déchiffrer et exécuter le binaire cible.

⚠️ **Avertissement** : Ce projet est strictement pédagogique et doit être exécuté uniquement dans une machine virtuelle Windows dédiée à l’analyse de logiciels malveillants.

---

## ⚙️ Prérequis
- Une machine virtuelle Windows (ex: [Windows 10 VM officielle](https://developer.microsoft.com/en-us/windows/downloads/virtual-machines/)).
- Un compilateur C (par ex. [MinGW](http://www.mingw.org/) ou MSVC).
- Un éditeur hexadécimal (HxD, 010 Editor) ou un désassembleur (Ghidra, IDA Free).
- Un antivirus installé dans la VM pour observer les détections éventuelles.

---

## 🚀 Utilisation

### 1. Compilation
Compiler le programme avec **MinGW** (exemple) :
```bash
gcc main.c -o binder.exe
```

### 2. Exécution
Exécuter le programme en lui passant comme argument un binaire Windows (par exemple `calc.exe`) :
```bash
binder.exe C:\Windows\System32\calc.exe
```

### 3. Fonctionnement
1. Le programme prend en entrée un exécutable.
2. Il chiffre le contenu de ce binaire.
3. Il ajoute un **padding de 101 Mo** pour tromper l’analyse heuristique.
4. Il incrémente un compteur de 1 jusqu’à **100001**.
5. Il lit l’heure système, lance un **sleep de 101 secondes**, puis revérifie.
6. Si le délai est bien passé, il déchiffre et exécute le programme initial.

---

## 🔎 Vérification / Audit

1. **Comparer le hash du binaire avant/après chiffrement**  
   - Utiliser un outil comme `certutil` sous Windows :  
   ```bash
   certutil -hashfile calc.exe SHA256
   certutil -hashfile calc_encrypted.exe SHA256
   ```

2. **Analyse hexadécimale**  
   - Ouvrir le fichier avant et après chiffrement avec un éditeur hexadécimal.  
   - Vérifier que la structure et le contenu ont été modifiés.

3. **Test d’exécution différée**  
   - Lancer le binaire modifié.  
   - Vérifier qu’il ne s’exécute qu’après **101 secondes**.  
   - Confirmer qu’il lance bien le programme original (`calc.exe` par ex.).

---

## 📚 Aspects pédagogiques
- **Détection antivirus** : comprendre comment fonctionnent les signatures statiques, l’analyse heuristique et dynamique.  
- **Contournement** : observer l’impact du chiffrement, du padding et du délai artificiel sur la détection.  
- **Éthique** : ce projet ne doit en aucun cas être utilisé en dehors d’un cadre académique ou de recherche en cybersécurité.

---

## 👨‍💻 Auteur
Projet réalisé dans le cadre d’un laboratoire de cybersécurité afin d’étudier les mécanismes de détection et d’évasion des antivirus.
