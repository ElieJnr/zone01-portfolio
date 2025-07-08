package port

import (
	"flag"
	"fmt"
	"net"
	"os"
	"strconv"
	"time"
)

func ScanPort(protocol, hostname string, port int) bool {
	adress := hostname + ":" + strconv.Itoa(port)
	conn, err := net.DialTimeout(protocol, adress, 2*time.Second)
	if err != nil {
		return false
	}
	defer conn.Close()
	return true
}

func Flag_Handle() {
	useUDP := flag.Bool("u", false, "Utiliser le protocole UDP.")
	useTCP := flag.Bool("t", false, "Utiliser le protocole TCP.")

	flag.Usage = func() {
		fmt.Fprintf(os.Stderr, "Usage: %s [-u|-t] <adresse_ip>\n", os.Args[0])
		fmt.Fprintf(os.Stderr, "Options:\n")
		flag.PrintDefaults()
	}
	
	flag.Parse()

	if *useUDP == *useTCP {
		fmt.Println("Erreur : Vous devez choisir exactement un protocole (-u ou -t).")
		flag.Usage()
		os.Exit(1)
	}


	if len(flag.Args()) != 1 {
		fmt.Println("Erreur : Vous devez fournir exactement une adresse IP après le flag.")
		flag.Usage()
		os.Exit(1)
	}

	ipAddress := flag.Args()[0]
	var protocol string

	if *useUDP {
		protocol = "UDP"
	} else {
		protocol = "TCP"
	}

	fmt.Printf("Protocole : %s, Adresse IP : %s\n", protocol, ipAddress)
}
