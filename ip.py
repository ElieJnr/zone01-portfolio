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
        print("❌ Adresse IP invalide.")
        return

    url = f"http://ip-api.com/json/{ip_address}"
    try:
        response = requests.get(url)
        if response.status_code == 200:
            data = response.json()

            if data.get('status') != 'success':
                print("❌ Adresse IP non trouvée ou inaccessible.")
                return

            isp = data.get('isp', 'Inconnu')
            lat = data.get('lat', 'N/A')
            lon = data.get('lon', 'N/A')

            print(f"ISP: {isp}")
            print(f"City Lat/Lon: ({lat}) / ({lon})")

        else:
            print(f"Erreur {response.status_code} : {response.text}")
    except requests.RequestException as e:
        print(f"Erreur réseau : {e}")
