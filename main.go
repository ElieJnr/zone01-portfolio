package main

import (
	Aaw "Aaw/functions"
	"fmt"
	"log"
	"net/http"
)

type Resultat struct {
	Resultat string
}

func main() {
	http.HandleFunc("/", Aaw.HomePage)

	http.HandleFunc("/ascii-art", Aaw.AsciiPage)

	fmt.Println("Server actually run on : http://localhost:8080")

	log.Fatal(http.ListenAndServe(":8080", nil))

}
