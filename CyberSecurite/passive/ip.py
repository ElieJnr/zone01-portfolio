import ipaddress
import requests

def is_valid_ip(ip):
    try:
        ip_obj = ipaddress.ip_address(ip)
        return True
    except ValueError:
        return False

def handle_ip(ip_address):
    if not is_valid_ip(ip_address):
        with open("result.txt", "w") as f:
            f.write("❌ Adresse IP invalide.\n")
        return

    url = f"http://ip-api.com/json/{ip_address}"
    try:
        response = requests.get(url)
        if response.status_code == 200:
            data = response.json()

            if data.get('status') != 'success':
                with open("result.txt", "w") as f:
                    f.write("❌ Adresse IP non trouvée ou inaccessible.\n")
                return

            isp = data.get('isp', 'Inconnu')
            lat = data.get('lat', 'N/A')
            lon = data.get('lon', 'N/A')

            with open("result.txt", "w") as f:
                f.write(f"ISP: {isp}\n")
                f.write(f"City Lat/Lon: ({lat}) / ({lon})\n")

        else:
            with open("result.txt", "w") as f:
                f.write(f"Erreur {response.status_code} : {response.text}\n")
    except requests.RequestException as e:
        with open("result.txt", "w") as f:
            f.write(f"Erreur réseau : {e}\n")
