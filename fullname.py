from selenium import webdriver
from selenium.webdriver.firefox.options import Options
from selenium.webdriver.common.by import By
from selenium.webdriver.support.ui import WebDriverWait
from selenium.webdriver.support import expected_conditions as EC
import time

def handle_fullname(fullname):
    try:
        first_name, last_name = fullname.strip().split(" ", 1)
    except ValueError:
        with open("result.txt", "w", encoding="utf-8") as f:
            f.write("❌ Veuillez entrer un prénom et un nom séparés par un espace.\n")
        return

    format_fullname = f"{first_name}.{last_name}".lower()

    options = Options()
    options.add_argument("--headless")
    driver = webdriver.Firefox(options=options)

    try:
        driver.get(f"https://www.pagesjaunes.fr/pagesblanches/r/{format_fullname}")

        WebDriverWait(driver, 10).until(
            EC.presence_of_all_elements_located((By.CSS_SELECTOR, "li.bi"))
        )

        fiches = driver.find_elements(By.CSS_SELECTOR, "li.bi")

        for li in fiches:
            try:
                nom_complet = li.find_element(By.CSS_SELECTOR, "h3").text.strip().lower()
                if first_name.lower() in nom_complet and last_name.lower() in nom_complet:
                    try:
                        adresse = li.find_element(By.CLASS_NAME, "bi-address").text.strip()
                        adresse = adresse.split("Voir le plan")[0].strip()
                        adresse_lines = adresse.split("\n") if "\n" in adresse else adresse.split(", ")
                        street = adresse_lines[0]
                        city = adresse_lines[1] if len(adresse_lines) > 1 else ""
                    except:
                        street = "Adresse introuvable"
                        city = ""

                    try:
                        bouton_tel = li.find_element(By.CLASS_NAME, "btn_tel")
                        driver.execute_script("arguments[0].click();", bouton_tel)
                        time.sleep(1)
                        numero = li.find_element(By.CLASS_NAME, "number-contact").text.strip()
                        numero = numero.replace("Tél :", "").strip()
                    except:
                        numero = "Téléphone introuvable"

                    with open("result.txt", "w", encoding="utf-8") as f:
                        f.write(f"First name: {first_name.capitalize()}\n")
                        f.write(f"Last name: {last_name.capitalize()}\n")
                        f.write(f"Address: {street}\n")
                        if city:
                            f.write(f"         {city}\n")
                        f.write(f"Number: {numero}\n")
                    break
            except:
                continue
        else:
            with open("result.txt", "w", encoding="utf-8") as f:
                f.write("❌ Aucun résultat correspondant trouvé dans les pages jaunes\n")
    except Exception as e:
        with open("result.txt", "w", encoding="utf-8") as f:
            f.write("❌ Une erreur s'est produite et par conséquent les pages jaunes n'ont pu fournir aucun résultat\n")
    finally:
        driver.quit()
