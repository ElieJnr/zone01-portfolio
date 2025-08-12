
# Web Hack - To-Do List

## 1. Préparation de l’environnement
- [ ] Déployer **webhack.zip** en local dans un environnement isolé (VM, Docker, etc.).
- [ ] Configurer DVWA pour qu’il soit pleinement fonctionnel (DB, droits, etc.).
- [ ] Comprendre les différents niveaux de sécurité DVWA (`Low`, `Medium`, `High`).

## 2. Choix des vulnérabilités
- [ ] Explorer tous les modules DVWA et noter ceux qui semblent exploitables facilement.
- [ ] Sélectionner **3 vulnérabilités** à utiliser pour l’audit.
- [ ] Documenter où elles se trouvent et leur type (injection, upload, XSS, etc.).

## 3. Exploitation contrôlée
- [ ] Reproduire l’exploitation de chaque vulnérabilité **en local**.
- [ ] Capturer des preuves (captures d’écran, logs).
- [ ] Comprendre le mécanisme interne de chaque faille (code source + fonctionnement).

## 4. Webshell PHP
- [ ] Développer un webshell minimal en PHP (ajout fichier, suppression, exécution commande).
- [ ] Tester son fonctionnement dans un dossier du serveur.
- [ ] Trouver quelle vulnérabilité permet de le placer (upload, inclusion, etc.).
- [ ] Vérifier qu’il fonctionne après déploiement.

## 5. Corrections
- [ ] Identifier les correctifs nécessaires pour chaque faille choisie.
- [ ] Appliquer les correctifs dans le code (validation, filtrage, permissions…).
- [ ] Re-tester DVWA pour confirmer que les failles sont corrigées.

## 6. Documentation (`README.md`)
- [ ] Décrire l’environnement utilisé et comment le déployer.
- [ ] Expliquer chaque vulnérabilité :
  - Ce que c’est.
  - Comment elle a été exploitée.
  - Comment elle a été corrigée.
- [ ] Documenter le fonctionnement du webshell.
- [ ] Ajouter captures et explications claires.
- [ ] Faire une conclusion avec les enseignements tirés.

## 7. Audit final
- [ ] Vérifier que les **3 vulnérabilités** sont exploitables puis corrigées.
- [ ] Vérifier que le webshell PHP :
  - Ajoute un fichier.
  - Supprime un fichier.
  - Exécute une commande.
- [ ] Vérifier que tous les fichiers obligatoires sont présents dans le repo.
- [ ] Faire un test blanc de présentation orale (expliquer failles + corrections).
