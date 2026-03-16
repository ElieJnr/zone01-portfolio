# Injector - Binder ELF64 (version simple)

## Objectif
Construire une version **la plus simple possible** d'un binder qui fusionne 2 exécutables ELF64 Linux en un seul fichier de sortie.

Comportement visé (MVP):
- on lance le binaire fusionné;
- il exécute `host` puis `payload` (ou l'ordre inverse, mais rester constant).

## Périmètre MVP (important)
Pour éviter de se perdre, fixer des contraintes strictes:
- Linux x86_64 uniquement;
- ELF64 little-endian uniquement;
- fichiers d'entrée de type `ET_EXEC` (pas de PIE au début);
- pas d'obfuscation, pas de chiffrement;
- pas de persistance ni de comportement furtif.

## Stratégie la plus simple
Au lieu de patcher directement l'ELF du host (complexe), utiliser un **stub loader**:

1. Le binaire final contient:
   - le loader (un exécutable ELF64),
   - les octets de `host`,
   - les octets de `payload`,
   - un trailer avec métadonnées.
2. Au runtime, le loader:
   - lit son propre fichier (`/proc/self/exe`),
   - retrouve le trailer via une magic value,
   - extrait `host` et `payload` dans `/tmp`,
   - exécute les deux binaires dans l'ordre défini,
   - nettoie les fichiers temporaires.

Cette approche valide rapidement le concept "2 ELF -> 1 ELF" sans toucher aux Program Headers.

## Format binaire proposé
Layout du fichier de sortie:

```text
[loader ELF]
[host bytes]
[payload bytes]
[MAGIC: 8 bytes, ex: BNDR64\0\1]
[host_len: u64 LE]
[payload_len: u64 LE]
```

Le loader lit les 24 derniers bytes pour récupérer `magic`, `host_len`, `payload_len`, puis reconstruit les offsets.

## Plan de travail recommandé
1. **Validation ELF**
   - vérifier magic ELF (`0x7fELF`);
   - vérifier classe 64-bit (`EI_CLASS = 2`);
   - vérifier machine x86_64 (`e_machine = 62`).
2. **Binder (outil de build)**
   - CLI: `binder <host> <payload> <output>`;
   - lire `host` et `payload` en bytes;
   - lire le binaire `loader` précompilé;
   - écrire `output = loader + host + payload + trailer`;
   - `chmod +x output`.
3. **Loader runtime**
   - ouvrir `/proc/self/exe`;
   - parser le trailer;
   - écrire deux fichiers temporaires (`/tmp/.hXXXX`, `/tmp/.pXXXX`);
   - exécuter via `std::process::Command`;
   - supprimer les temporaires.
4. **Tests**
   - vérifier exécution simple;
   - vérifier codes de retour;
   - vérifier comportement quand un input n'est pas ELF64.

## Structure de repo conseillée
```text
injector/
  README.md
  binder/               # outil qui génère le binaire fusionné
  loader/               # stub runtime minimal
  exec/                 # binaires de test
```

Si vous gardez un seul crate Rust, vous pouvez aussi faire:
- `binder/src/main.rs` pour la partie build;
- `binder/src/bin/loader.rs` pour le loader.

## Exemple de workflow local
Avec vos fichiers actuels (`exec/bin`, `exec/bin2`):

```bash
cd binder
cargo run -- ../exec/bin ../exec/bin2 ../exec/bound
../exec/bound
```

Résultat attendu (exemple):
```text
Hello World!
Hello Kendi
```

## Définition de "Done" pour la version simple
- un `bound` exécutable est généré;
- `bound` exécute les deux programmes de test;
- si un fichier d'entrée n'est pas ELF64, erreur claire et sortie non-zéro;
- README documente build + usage + limites.

## Limites connues (acceptées pour MVP)
- usage de fichiers temporaires `/tmp`;
- pas de support PIE/dynamiques complexes;
- pas de fusion "in-place" d'un hôte existant.

## Évolutions après MVP
1. Exécution en mémoire (`memfd_create`) pour éviter `/tmp`.
2. Support PIE (`ET_DYN`) et cas dynamiques.
3. Compression/chiffrement de payload.
4. Intégrité (hash du payload) dans le trailer.
