# Rust

Ce dossier contient des projets orientés systemes, reseau et simulation.

## Projets

### 0-shell
- Objectif: implementer un shell Unix minimal avec commandes internes et job control.
- Technologies: Rust, `libc`, gestion processus/signaux.
- Apports: execution foreground/background, gestion des jobs, outils de base de shell.

### filler
- Objectif: moteur de decision de placement sur jeu de grille competitif.
- Technologies: Rust, parsing STDIN, heuristiques.
- Apports: evaluation d'etat de plateau, choix de coups sous contrainte de temps.

### localhost
- Objectif: serveur HTTP/1.1 non bloquant configurable.
- Technologies: Rust, `epoll`, `libc`, `serde`, `toml`, CGI.
- Apports: I/O non bloquantes, routage configurable, gestion methods/upload/chunked, gestion erreurs HTTP.

### multiplayer-fps
- Objectif: base technique d'un FPS multijoueur en UDP.
- Technologies: Rust, sockets UDP, Bevy, `serde_json`.
- Apports: protocoles de messages, synchro client/serveur, structure modulaire reseau/gameplay.

### rt
- Objectif: rendu ray tracing de scenes 3D vers image PPM.
- Technologies: Rust, geometrie 3D, materiaux, lumiere.
- Apports: modelisation mathematique, pipeline de rendu, parametrage camera/scene.

### smart-road
- Objectif: simulation de trafic sur intersection avec detection de collisions.
- Technologies: Rust, SDL2, `rand`, `uuid`.
- Apports: logique de priorites, simulation temps reel, calcul/statistiques de risque trafic.

## Apports globaux

- Maitrise de composants bas niveau (reseau, system calls, perf).
- Modelisation de problemes complexes en Rust.
- Construction de projets modulaires maintenables.
