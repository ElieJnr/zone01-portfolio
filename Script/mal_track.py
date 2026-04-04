import os
import subprocess
import winreg
import socket

# Configuration
MALWARE_NAME = "blackrat.exe"
MALWARE_PATH = f"C:\\Users\\Public\\{MALWARE_NAME}"
REG_PATH = r"Software\Microsoft\Windows\CurrentVersion\Run"

def kill_process(name):
    try:
        subprocess.run(["taskkill", "/f", "/im", name], check=True, stdout=subprocess.DEVNULL)
        print(f"[+] Processus {name} tué avec succès.")
    except subprocess.CalledProcessError:
        print(f"[-] Processus {name} non trouvé ou erreur lors de l'arrêt.")

def delete_registry_key(name):
    try:
        reg = winreg.ConnectRegistry(None, winreg.HKEY_CURRENT_USER)
        key = winreg.OpenKey(reg, REG_PATH, 0, winreg.KEY_ALL_ACCESS)
        winreg.DeleteValue(key, name)
        print(f"[+] Clé de registre '{name}' supprimée.")
    except FileNotFoundError:
        print("[-] Clé de registre non trouvée.")
    except Exception as e:
        print(f"[-] Erreur lors de la suppression de la clé : {e}")

def delete_file(path):
    if os.path.exists(path):
        try:
            os.remove(path)
            print(f"[+] Fichier {path} supprimé.")
        except Exception as e:
            print(f"[-] Erreur lors de la suppression : {e}")
    else:
        print(f"[-] Fichier {path} introuvable.")

def find_attacker_ip():
    try:
        output = subprocess.check_output("netstat -n -o", shell=True).decode()
        lines = output.splitlines()
        for line in lines:
            if "ESTABLISHED" in line and "127.0.0.1" not in line:
                ip = line.split()[2]
                print(f"[+] Adresse IP suspecte détectée : {ip}")
                return
        print("[-] Aucune connexion suspecte détectée.")
    except Exception as e:
        print(f"[-] Erreur netstat : {e}")

if __name__ == "__main__":
    print("[*] Démarrage de mal-track...")
    kill_process(MALWARE_NAME)
    delete_registry_key("blackrat")  # ou un nom de clé précis
    delete_file(MALWARE_PATH)
    find_attacker_ip()
