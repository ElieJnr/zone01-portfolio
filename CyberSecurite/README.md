# CyberSecurite

Ce dossier regroupe des projets de pratique offensive/defensive en environnement de laboratoire.

## Projets

### active
- Objectif: scanner des ports TCP/UDP sur une IP (port unique ou plage).
- Technologies: Go (`net`, `flag`, `DialTimeout`).
- Apports: gestion de timeouts reseau, validation d'entrees CLI, structuration d'un outil de reconnaissance.

### evasion
- Objectif: observer des techniques basiques de contournement antivirus en lab.
- Technologies: C, API Windows, XOR, CRC32.
- Apports: manipulation de binaires, chiffrement/dechiffrement simple, temporisation d'execution.

### hole-in-bin
- Objectif: resoudre des exercices de patch binaire et de detournement de flux.
- Technologies: `objdump`, `xxd`, edition hexadecimale, assembleur x86.
- Apports: lecture de desassemblage, endianess, patch de comparaisons/sauts, correction de comportements runtime.

### injector
- Objectif: fusionner/injecter des sections ELF entre deux binaires.
- Technologies: Rust, `goblin`, `iced-x86`, `memmap2`.
- Apports: comprehension des headers/sections ELF, relocation d'adresses, patch de code machine.

### inspector-image
- Objectif: extraire des informations cachees dans une image.
- Technologies: Python, `exifread`, `strings`, regex.
- Apports: extraction EXIF (GPS), recherche d'artefacts stego (bloc PGP), automatisation forensique simple.

### local
- Objectif: realiser une chaine complete d'exploitation locale sur VM vulnerable.
- Technologies: Nmap, ARP, DIRB, FTP, shell PHP, SSH.
- Apports: enchainement recon -> acces initial -> escalation, formalisation de recommandations de correction.

### mal-track
- Objectif: detecter et supprimer un malware de test sous Windows.
- Technologies: PowerShell, Python, `taskkill`, registre Windows, `netstat`.
- Apports: suppression de persistence, nettoyage d'artefacts, triage de connexions suspectes.

### malware
- Objectif: implementation pedagogique d'un couple encryptor/decryptor type ransomware.
- Technologies: C++, AES-256-CBC, OpenSSL, scripts de build.
- Apports: workflow de chiffrement fichier, gestion cle/IV, pipeline de restauration controlee.

### obfuscator
- Objectif: demonstrer un comportement polymorphique (modification de signature).
- Technologies: Python, auto-modification de code.
- Apports: comprehension des limites de detection statique et de la variabilite binaire/script.

### passive
- Objectif: faire de la collecte OSINT passive (nom, IP, username).
- Technologies: Python, Selenium, Requests, SocialScan.
- Apports: orchestration de sources ouvertes, normalisation de resultats, sorties exploitables en enquete.

### web-hack
- Objectif: analyser/exploiter des vulns web DVWA (low/medium).
- Technologies: Burp Suite, Python, Selenium.
- Apports: pratique brute-force/SQLi/upload, analyse des contournements, contre-mesures cote serveur.

## Apports globaux

- Reverse engineering binaire (analyse + patch).
- Methodologie pentest web/local avec traces reproductibles.
- Capacite a passer de l'exploitation a la remediation technique.
