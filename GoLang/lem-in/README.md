# LEM IN
Bienvenue dans le projet <font color = "orange"> LEM IN</font> ! <br>
Si c'est votre première fois ici, nous sommes heureux de vous accueillir !<br> Nous espérons que vous trouverez ce projet utile. Nous vous encourageons à contribuer, poser des questions et collaborer avec nous.
## Table des matières

- [LEM IN](#lem-in)
  - [Table des matières](#table-des-matières)
  - [Description](#description)
  - [Auteurs](#auteurs)
  - [Usage](#usage)
  - [Détails de l'implémentation : Algorithme](#détails-de-limplémentation--algorithme)
  - [Contributions](#contributions)
  - [Licence](#licence)

## Description

Ce projet a pour but de vous faire coder une version numérique d'une fourmilière.

Créez un programme lem-in qui lira un fichier (décrivant les fourmis et la colonie) donné en argument.

Après avoir trouvé le chemin le plus rapide, lem-in affichera le contenu du fichier passé en argument et chaque déplacement des fourmis d'une pièce à l'autre.<br/> 

Pour plus d'informations cliquer [ici](https://github.com/01-edu/public/tree/master/subjects/lem-in)

## Auteurs

- [ousmasene](https://learn.zone01dakar.sn/git/ousmasene)
- [mbadiao](https://learn.zone01dakar.sn/git/mbadiao)
- [babacandiaye](https://learn.zone01dakar.sn/git/babacandiaye)
- [emalo](https://learn.zone01dakar.sn/git/emalo)

## Usage 

Avant d'utiliser ce programme, assurez-vous d'avoir Go installé sur votre système. Pour l'installer, suivez les instructions sur le site officiel de Go : [https://golang.org/doc/install](https://golang.org/doc/install).

Une fois Go installé, suivez ces étapes pour installer ce programme :

1. Clonez ce dépôt sur votre machine :

   ```shell
   git clone https://learn.zone01dakar.sn/git/ousmasene/lem-in.git
   ```
2. Accédez au répertoire du projet :

   ```shell
   cd lem-in
   ```
3. Exécutez le programme avec la commande suivante :

   ```shell
   go run . <fichier.txt>
   ```
## Détails de l'implémentation : Algorithme

**Implémentation technique :**

Le programme lit un fichier (décrivant les fourmis et la colonie) passé en argument. Ensuite, il affichera une erreur si les données du fichier sont erronées, sinon il les enverra au traitement.<br>

Ensuite, le programme recherche tous les chemins menant à une fin, c'est-à-dire ceux partant du point de départ jusqu'au point d'arrivée. Sur ces chemins, il sélectionne ceux qui n'ont pas de conflits et qui sont les plus rapides.<br>

Après avoir trouvé le chemin le plus rapide, lem-in affiche le contenu du fichier passé en argument ainsi que chaque déplacement des fourmis d'une pièce à l'autre.<br>

## Contributions

Les contributions à ce projet sont les bienvenues ! Si vous souhaitez contribuer, veuillez ouvrir une demande d'extraction (pull request) et nous examinerons vos modifications.

## Licence

Ce projet est sous licence [zone01](LICENSE).