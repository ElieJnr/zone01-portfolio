 🛠️ HOLE IN BIN – 
 Préparation et Contournement des Droits

Ce document explique comment préparer l’environnement de travail pour l’exercice 01 du projet **Hole-In-Bin**, en contournant les restrictions liées à l’absence de privilèges `sudo`.

---

## 🎯 Objectif

- Travailler sur une **copie locale modifiable** du binaire `bin`
- Éviter les erreurs liées aux permissions (`E212`, `Permission denied`, etc.)

---

## 📌 Contexte

Le binaire original est stocké dans :

/opt/hole-in-bin/ex01/bin

yaml
Copier
Modifier

Mais ce dossier appartient souvent à `root`, et tu n’as **pas les droits d’écriture**.  
Pour résoudre cela, on crée une copie personnelle du fichier.

---

## ✅ Étapes à suivre

### 1. Créer un dossier de travail local

```bash
mkdir -p ~/hole-in-bin/ex01
Cela crée le répertoire hole-in-bin/ex01 dans ton dossier personnel (~).

2. Copier le binaire dans ton répertoire
bash
Copier
Modifier
cp /opt/hole-in-bin/ex01/bin ~/hole-in-bin/ex01/
Cela te permet d’obtenir une copie modifiable du binaire sans avoir besoin de sudo.

3. Aller dans le dossier
bash
Copier
Modifier
cd ~/hole-in-bin/ex01
Tu peux maintenant désassembler, éditer, ou exécuter le fichier sans restrictions.

📦 Structure du dossier attendue
python
Copier
Modifier
~/hole-in-bin/ex01/
├── bin        ← binaire copié (modifiable)
🛠️ Commandes utiles
Commande	Rôle
mkdir -p ~/hole-in-bin/ex01	Créer l’arborescence locale
cp /opt/hole-in-bin/ex01/bin .	Copier le binaire dans le dossier
cd ~/hole-in-bin/ex01	Se déplacer dans le dossier de travail

🚀 Prochaine étape
Tu peux maintenant utiliser les outils comme objdump, vim, xxd, etc. pour analyser et modifier le binaire.