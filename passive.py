import argparse
from ip import handle_ip
from fullname import handle_fullname
from username import handle_username




parser = argparse.ArgumentParser(description="Cherche une IP ou un nom complet.")

group = parser.add_mutually_exclusive_group(required=True)
group.add_argument('--fn', type=str, help='Nom complet (ex: Jean Dupont)')
group.add_argument('--ip', type=str, help="Adresse IP (ex: 8.8.8.8)")
group.add_argument('--u', type=str, help="Username (ex: @user01)")

args = parser.parse_args()

if args.fn:
    fullname_parts = args.fn.strip().split()
    if len(fullname_parts) != 2:
        print("❌ Usage incorrect : veuillez fournir un prénom et un nom. Exemple : --fn 'Jean Dupont'")
    else:
        handle_fullname((args.fn).strip())

elif args.ip:
    handle_ip((args.ip).strip())
elif args.u:
    username_parts = args.u.strip().split()
    if len(username_parts) != 1:
        print("❌ Usage incorrect : veuillez fournir un username. Exemple : --u='username'")
    else:
        if 3<= len(args.u)<=20:
            handle_username((args.u).strip())   
        else:
            print("Error: The string must be between 3 and 20 characters long.")
