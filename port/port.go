package port

import (
	"flag"
	"fmt"
	"net"
	"os"
	"strconv"
	"strings"
	"time"
)

func ScanPort(protocol, hostname string, port int) bool {
	adress := hostname + ":" + strconv.Itoa(port)
	conn, err := net.DialTimeout(protocol, adress, 1*time.Second)
	if err != nil {
		return false
	}
	defer conn.Close()
	return true
}

func Flag_Handle() {
	useUDP := flag.Bool("u", false, "Utiliser le protocole UDP.")
	useTCP := flag.Bool("t", false, "Utiliser le protocole TCP.")
	usePort := flag.Bool("p", false, "Preciser le port a verifier")
	help := flag.Bool("help", false, "Aide")

	flag.Usage = func() {
		fmt.Fprintf(os.Stderr, "Usage: go run . [-u|-t] [-p] <adresse_ip> <port_number> \n")
		fmt.Fprintf(os.Stderr, "Options:\n")
		flag.PrintDefaults()
	}

	flag.Parse()

	if *help {
		fmt.Println("Usage: go run . [-u|-t] [-p] <adresse_ip> <port_number>\nOptions: -p               Range of ports to scan \n-u               UDP scan\n-t               TCP scan\n-help           Show this message and exit.")
		return
	}

	if *useUDP == *useTCP {
		fmt.Println("Erreur : Vous devez choisir exactement un protocole (-u ou -t).")
		flag.Usage()
		os.Exit(1)
	}

	if !*usePort {
		fmt.Println("usePort: ", *usePort)
		fmt.Println("Erreur : erreur sur le choix du flag -p")
		flag.Usage()
		os.Exit(1)
	}

	if len(flag.Args()) != 2 {
		flag.Usage()
		os.Exit(1)
	}

	if !IsIp(flag.Args()[0]) {
		fmt.Println("Erreur adresse ip incorrect")
		flag.Usage()
		os.Exit(1)
	}

	ports := Ports(flag.Args()[1])

	var protocol string

	if *useUDP {
		protocol = "udp"
	} else {
		protocol = "tcp"
	}
	if len(ports) == 1 {
		fmt.Printf("Port %v is %v\n", ports[0], isOpen(ScanPort(protocol, flag.Args()[0], ports[0])))
	} else {
		for i := ports[0]; i <= ports[1]; i++ {
			fmt.Printf("Port %v is %v\n", i, isOpen(ScanPort(protocol, flag.Args()[0], i)))
		}
	}
}

func IsIp(ip string) bool {
	parse_ip := net.ParseIP(ip)
	return !(parse_ip == nil)
}

func Ports(p string) []int {
	ports := strings.Split(p, "-")
	if len(ports) != 2 && len(ports) != 1 {
		fmt.Println("Erreur: Port mal defini\n Usage: ")
		os.Exit(1)
	}
	for _, port := range ports {
		if !CheckPort(port) {
			fmt.Println("Erreur: Numero de port incorrect")
			os.Exit(1)
		}
	}
	if len(ports) == 1 {
		val, err := strconv.Atoi(ports[0])
		if err != nil {
			fmt.Printf("Erreur de conversion du port: %v\n", err)
			os.Exit(1)
		}
		return []int{val}
	}
	if ports[0] > ports[1] {
		fmt.Println("Erreur: Le port de depart ne peux etre superieur au port de fin")
		os.Exit(1)
	}
	Start, err00 := strconv.Atoi(ports[0])
	end, err01 := strconv.Atoi(ports[1])
	if err00 != nil || err01 != nil {
		fmt.Printf("Start Err: %v, End err: %v", err00, err01)
		os.Exit(1)
	}
	var tab []int
	tab = append(tab, Start)
	tab = append(tab, end)
	return tab
}

func CheckPort(port string) bool {
	str_to_int, err := strconv.Atoi(port)

	if err != nil {
		return false
	}
	if str_to_int < 0 || str_to_int > 65535 {
		return false
	}
	return true
}

func isOpen(b bool) string {
	if b {
		return "open"
	}
	return "close"
}
