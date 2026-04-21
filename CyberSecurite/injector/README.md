# Injector

Un outil Rust pour injecter le contenu d'un binaire ELF dans un autre.

## Objectif

Prendre un ELF cible (`bin1`) et y injecter le contenu d'un ELF source (`bin2`)
pour produire un binaire fusionné.

## Prérequis

- Linux x86_64
- Rust + Cargo
- Deux binaires ELF 64 bits en entrée

## Build

```bash
cd elf_merger
cargo build --release
```

Le binaire est généré ici:

```bash
elf_merger/target/release/elf_merger
```

## Compiler les fichiers assembleur en ELF

Depuis la racine du projet:

```bash
nasm -f elf64 exec/bin.asm -o exec/bin.o
ld -m elf_x86_64 exec/bin.o -o exec/bin

nasm -f elf64 exec/bin2.asm -o exec/bin2.o
ld -m elf_x86_64 exec/bin2.o -o exec/bin2
```

Vérification:

```bash
file exec/bin exec/bin2
./exec/bin
./exec/bin2
```

## Utilisation

```bash
cargo run <bin1> <bin2> [output]
```

- `bin1`: binaire principal
- `bin2`: binaire injecté
- `output` (optionnel): chemin du fichier de sortie

Si `output` est omis, `bin1` est modifié directement.

## Exemple rapide

Depuis la racine du projet:

```bash
cargo run --manifest-path elf_merger/Cargo.toml -- exec/bin exec/bin2 /tmp/merged_test
chmod +x /tmp/merged_test
/tmp/merged_test
```

Sortie attendue:

```text
Hello World!
Hello Kendi
```

## Limites connues

- Projet orienté démonstration/éducatif.
- Dépend de motifs d'instructions spécifiques (détection de sortie dans `bin1`).
- Ne fonctionne pas sur tous les ELF génériques (ex: certains binaires système dynamiques).
