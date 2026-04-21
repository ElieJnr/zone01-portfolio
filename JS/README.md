# JavaScript

Ce dossier regroupe des projets frontend interactifs et temps reel.

## Projets

### bomberman-dom
- Objectif: jeu Bomberman multijoueur en DOM (sans canvas).
- Technologies: JavaScript modules, WebSocket, serveur Go/Node.
- Apports: synchronisation etat joueur en temps reel, boucle de jeu, architecture UI modulaire.

### graphql
- Objectif: tableau de bord utilisateur base sur API GraphQL.
- Technologies: JavaScript vanilla, Fetch, GraphQL, HTML/CSS.
- Apports: auth token, construction de requetes GraphQL, visualisation de metriques.

### make-your-game
- Objectif: jeu Brick Breaker en JS/DOM avec contraintes de fluidite.
- Technologies: JavaScript, `requestAnimationFrame`, gestion clavier/collision.
- Apports: controle de perf front, logique d'animation stable, gestion etat pause/restart/score.

### real-time-forum
- Objectif: forum avec messagerie et notifications en temps reel.
- Technologies: Go backend, SQLite, WebSocket, frontend JS.
- Apports: integration front/back temps reel, messages live, indicateur de saisie, historique conversation.

### social-network
- Objectif: reseau social complet (auth, posts, groupes, chat, events).
- Technologies: Go + SQLite + WebSocket, Next.js/React, Tailwind, Docker.
- Apports: architecture full-stack, gestion de confidentialite, realtime multi-fonctions, orchestration multi-services.

## Apports globaux

- Conception d'interfaces dynamiques avec logique metier non triviale.
- Synchronisation temps reel front/back.
- Integration API moderne (GraphQL, WebSocket, REST).
