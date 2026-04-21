# GoLang

Ce dossier contient des projets Go orientés backend, parsing et algorithmique.

## Projets

### ascii-art
- Objectif: convertir un texte en representation ASCII via des polices bannieres.
- Technologies: Go, parsing de fichiers texte, CLI.
- Apports: gestion de format d'entree, mapping caractere -> pattern, rendu en sortie terminal.

### ascii-art-web
- Objectif: exposer la generation ASCII via une interface web.
- Technologies: Go `net/http`, templates HTML/CSS.
- Apports: routage HTTP, rendu serveur, separation logique metier / presentation.

### forum
- Objectif: construire un forum avec auth, posts, commentaires, likes et filtres.
- Technologies: Go, SQLite, UUID, bcrypt.
- Apports: gestion session/cookies, persistance SQL, middleware HTTP.

### go-reloaded
- Objectif: corriger automatiquement un texte selon des regles de formatage.
- Technologies: Go, `regexp`, `strings`, `strconv`.
- Apports: pipeline de transformation de texte, normalisation linguistique, robustesse sur cas limites.

### groupie-tracker
- Objectif: recherche et filtrage de donnees artistes/groupe sur interface web.
- Technologies: Go, JSON, handlers, templates.
- Apports: consommation de donnees externes, logique de recherche, rendu dynamique.

### lem-in
- Objectif: optimiser le deplacement de fourmis dans un graphe de salles.
- Technologies: Go, parsing de fichier, modelisation graphe.
- Apports: validation stricte d'entree, detection d'erreurs de format, selection de chemins efficaces.

## Apports globaux

- Construction de services web avec la standard library Go.
- Qualite de parsing/validation de donnees.
- Resolution de problemes algorithmiques sous contraintes.
