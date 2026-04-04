$malwareName = "blackrat.exe"
$malwarePath = "C:\Users\Public\$malwareName"
$regPath = "HKCU:\Software\Microsoft\Windows\CurrentVersion\Run"
$regKeyName = "blackrat"

Write-Host "[*] Lancement de mal-track..."

# 1. Tuer le processus
$proc = Get-Process | Where-Object { $_.Name -eq ($malwareName -replace ".exe", "") }
if ($proc) {
    $proc | Stop-Process -Force
    Write-Host "[+] Processus $malwareName tué."
} else {
    Write-Host "[-] Processus $malwareName non trouvé."
}

# 2. Supprimer la clé de registre de démarrage
if (Test-Path "$regPath\$regKeyName") {
    Remove-ItemProperty -Path $regPath -Name $regKeyName -Force
    Write-Host "[+] Clé de registre $regKeyName supprimée."
} else {
    Write-Host "[-] Clé de registre $regKeyName non trouvée."
}

# 3. Supprimer le fichier
if (Test-Path $malwarePath) {
    Remove-Item $malwarePath -Force
    Write-Host "[+] Fichier supprimé : $malwarePath"
} else {
    Write-Host "[-] Fichier introuvable : $malwarePath"
}

# 4. Récupérer l’IP de l’attaquant via netstat
Write-Host "[*] Recherche des IP actives..."
$ips = netstat -n | Select-String "ESTABLISHED" | ForEach-Object {
    ($_ -split "\s+")[2]
} | Where-Object { $_ -notlike "127.*" }

if ($ips) {
    $ips | Sort-Object -Unique | ForEach-Object { Write-Host "[+] IP suspecte détectée : $_" }
} else {
    Write-Host "[-] Aucune connexion suspecte détectée."
}
