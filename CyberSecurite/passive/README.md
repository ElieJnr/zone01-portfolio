
# 🔍 Passive OSINT Tool

Un outil OSINT simple et efficace en ligne de commande pour rechercher des **informations publiques** à partir d'un **nom complet**, d'une **adresse IP** ou d’un **nom d'utilisateur**.

---

## 🧠 Qu'est-ce que l'OSINT ?

**OSINT** signifie *Open Source Intelligence*, ou "renseignement d'origine sources ouvertes".  
Il s'agit de la collecte et de l'analyse d'informations accessibles au public, sans interaction directe avec la cible. Ces données peuvent provenir de réseaux sociaux, de sites web, de registres publics, etc.

L'objectif de cet outil est de **démontrer l'utilité et les possibilités d'investigation passive** à des fins éducatives, professionnelles ou de cybersécurité.

---

## 🧪 Méthodes d'investigation utilisées

| Type de donnée | Source / Méthode |
|----------------|------------------|
| **Nom complet** | Recherche automatisée sur *pagesjaunes.fr* avec Selenium (adresse, numéro de téléphone) |
| **Adresse IP**  | Requête à l'API publique *ip-api.com* (ISP, latitude, longitude) |
| **Nom d'utilisateur** | Recherche sur 5 réseaux sociaux via la bibliothèque *socialscan* (présence et lien du profil) |

---

## ⚙️ Comment ça fonctionne ?

Le programme est lancé depuis le terminal avec une des trois options :

- `-fn` → pour chercher un **nom complet**
- `-ip` → pour chercher une **adresse IP**
- `-u` → pour chercher un **nom d'utilisateur**

Chaque module est indépendant et enregistre les résultats dans un fichier `result.txt` ou `results.txt`.

---

## 📦 Contenu du dépôt

- `passive.py` → Fichier principal, gestion des arguments et appels aux modules
- `fullname.py` → Module de recherche Pages Jaunes via Selenium
- `ip.py` → Recherche géolocalisée d’une adresse IP via API
- `username.py` → Recherche de nom d'utilisateur avec Socialscan
- `README.md` → Explication claire du projet
- `result.txt` / `results.txt` → Fichiers générés par le programme

✅ Tous les fichiers requis sont présents dans ce dépôt.

---

## 🖥️ Utilisation

### Prérequis
- Python 3.8+
- Firefox + geckodriver (pour Selenium)
- Modules : `selenium`, `requests`, `socialscan`

```bash
pip install selenium requests socialscan
```

### Commandes

```bash
python3 passive.py -fn "Jean Dupont"
```
> 🔁 Affiche et enregistre l'adresse et le numéro de téléphone si trouvés.

```bash
python3 passive.py -ip 8.8.8.8
```
> 🌍 Affiche et enregistre l’ISP et la position géographique de l’adresse IP.

```bash
python3 passive.py -u "user01"
```
> 📱 Vérifie la présence du username sur 5 plateformes sociales (Instagram, GitLab, Reddit, Tumblr, Twitter) et enregistre les liens.


---

## 🛑 Note

Ce projet est **à but éducatif uniquement**. Il ne doit pas être utilisé pour porter atteinte à la vie privée d’autrui.  
Pensez à toujours **respecter la législation en vigueur** sur la vie privée et la protection des données personnelles.

---

## 👨‍💻 Auteur

Elie Jean Malo  
Zone01 Dakar
