# TinyScanner

TinyScanner est un outil simple de scan de ports TCP/UDP écrit en Go.

## Fonctionnalités

- Scan de ports TCP ou UDP sur une adresse IP donnée
- Scan d'un port unique ou d'une plage de ports
- Validation des adresses IP et des numéros de ports
- Affichage du statut (open/close) de chaque port testé

## Utilisation

```bash
go run . [-u|-t] [-p] <adresse_ip> <port|port-début-port-fin>
```

### Options

- `-u` : Utiliser le protocole UDP
- `-t` : Utiliser le protocole TCP
- `-p` : Préciser le port ou la plage de ports à scanner (ex: `80` ou `20-80`)
- `--help` : Afficher l'aide

### Exemples

Scanner le port 80 en TCP :
```bash
go run . -t-p 192.168.1.1  80
```

Scanner les ports de 20 à 25 en UDP :
```bash
go run . -u -p 192.168.1.1 20-25
```

## Structure du code

- `ScanPort` : Teste l'ouverture d'un port donné
- `Flag_Handle` : Gère les arguments de la ligne de commande
- `IsIp` : Vérifie la validité d'une adresse IP
- `Ports` : Analyse et valide la plage de ports
- `CheckPort` : Vérifie la validité d'un numéro de port
- `isOpen` : Retourne "open" ou "close" selon l'état du port

## Prérequis

- Go 1.18 ou supérieur

