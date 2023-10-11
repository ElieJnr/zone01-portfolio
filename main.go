package main

import (
	"fmt"
	"log"
	"net/http"
)

type Resultat struct {
	Resultat string
}

func main() {
	http.HandleFunc("/", HomePage)

	http.HandleFunc("/ascii-art", AsciiPage)

	fmt.Println("Server actually run on : http://localhost:8080")

	log.Fatal(http.ListenAndServe(":8080", nil))

}
