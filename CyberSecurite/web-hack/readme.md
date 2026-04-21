---

# 📘 **Rapport d’Analyse de Vulnérabilités – DVWA (Low & Medium)**

## 🛠️ **Outils utilisés :** DVWA, BurpSuite, Navigateur (Firefox)

---

# ⭐ **1. Introduction**

Damn Vulnerable Web Application (DVWA) est une plateforme volontairement vulnérable destinée à l’apprentissage des techniques d’exploitation et à la compréhension des erreurs de sécurité courantes dans les applications web.

L’objectif de ce projet est de :

* Identifier et exploiter trois vulnérabilités majeures : **Brute Force**, **SQL Injection**, **File Upload**.
* Comparer les niveaux **Low** et **Medium** pour analyser les protections appliquées.
* Proposer des mesures correctives.

Ce rapport présente les étapes de l’exploitation et les conclusions obtenues.

---

# 🔧 **2. Méthodologie**

* Installation et configuration de DVWA en local.
* Réinitialisation de la base via `/setup.php`.
* Tests effectués sur les niveaux de sécurité **Low** puis **Medium**.
* Utilisation de **BurpSuite** pour intercepter, modifier et rejouer les requêtes HTTP.
* Documentation des résultats à l’aide de captures d’écran.

---

# 🔐 **3. Exploitation des Vulnérabilités**

---

## 🔓 **A. Brute Force**

### ▶️ **Niveau Low**

En niveau Low, aucune protection n’est en place.
Procédure :

1. Interception d’une tentative de connexion via BurpSuite.
2. Envoi de la requête à **Intruder**.
3. Placement du champ `password` comme position de payload.
4. Chargement d’une wordlist d’environ 100 mots.
5. Lancement de l’attaque → la réponse ayant une taille différente révèle le bon mot de passe.

**Résultat :**
Le mot de passe est trouvé sans difficulté grâce à l’absence totale de limites de tentatives.

---

### ▶️ **Niveau Medium**

En niveau Medium, DVWA ajoute un simple **délai entre les tentatives**, pour ralentir l’attaque.
Procédure identique à celle du niveau Low :

1. Interception de la requête de connexion.
2. Rejeu via Intruder.
3. Patience lors du délai volontaire imposé par le serveur.

**Résultat :**
L’attaque reste possible car le mot de passe utilisé appartient à une liste de mots de passe communs.
La protection Medium ralentit mais **n’empêche pas** le brute force.

---

## 💉 **B. SQL Injection**

### ▶️ **Niveau Low**

Le paramètre `id` est inséré tel quel dans la requête SQL sans validation.
Exploitation :

```
1' OR '1'='1
```

Cette expression rend la condition du `WHERE` toujours vraie → toutes les lignes sont retournées.

**Résultat :**
La base affiche tous les utilisateurs.

---

### ▶️ **Niveau Medium**

DVWA essaie de renforcer la sécurité via `intval()` ou via un menu déroulant limitant les valeurs possibles.
Cependant, la valeur peut être **modifiée dans le code HTML** :

```html
<option value="1 OR 1=1">1</option>
```

Une fois modifié :

* Le formulaire envoie `id=1 OR 1=1`.
* La condition SQL redevient toujours vraie.

**Résultat :**
L’injection SQL fonctionne toujours, malgré le contrôle superficiel du niveau Medium.

---

## 📂 **C. File Upload**

### ▶️ **Niveau Low**

Aucun contrôle n’est appliqué.
Un fichier `.php` est directement accepté et disponible dans le dossier `/hackable/uploads/`.

**Résultat :**
Un attaquant peut uploader un script malveillant et l’exécuter.

---

### ▶️ **Niveau Medium**

L’application vérifie uniquement l’**extension déclarée dans la requête**, mais pas le fichier réel.

Exploitation :

1. Upload d’un fichier `.php` → rejeté.
2. Interception de la requête via BurpSuite.
3. Modification du header MIME →

   ```
   Content-Type: image/jpeg
   ```
4. Renvoi de la requête modifiée.

**Résultat :**
Le fichier malveillant est accepté malgré son extension réelle.

---

# 🧪 **4. Analyse des Résultats**

* Les protections **Medium** de DVWA sont superficielles.
* Les contrôles sont placés côté client ou sont trop basiques (délai, vérification d’extension, cast numérique).
* Le serveur continue d’accepter des valeurs non prévues si on modifie la requête avant envoi.
* Les trois vulnérabilités restent **exploitées avec succès**.

---

# 🛡️ **5. Recommandations de Sécurité**

### 🔐 Brute Force

* Mise en place d’un captcha.
* Blocage après X tentatives.
* Délais progressifs, non constants.

### 💉 SQL Injection

* Utilisation de requêtes préparées (**prepared statements**).
* Validation stricte des entrées côté serveur.
* Suppression de toute concaténation directe dans SQL.

### 📂 File Upload

* Vérification **serveur** du type MIME et de l'extension.
* Analyse du contenu (Magic Bytes).
* Empêcher l’exécution des fichiers uploadés dans le même dossier.

---

# 🧾 **6. Conclusion**

Ce projet DVWA m’a permis d’expérimenter l’exploitation de vulnérabilités courantes et de comprendre en profondeur :

* comment une application peut être compromise,
* combien les protections superficielles sont insuffisantes,
* et pourquoi la sécurité doit être assurée **côté serveur**, pas seulement côté client.

Les niveaux Low et Medium montrent bien comment une mauvaise validation des entrées ou une protection mal pensée reste contournable.

---