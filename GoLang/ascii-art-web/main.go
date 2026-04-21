package main

import (
	Aaw "Aaw/functions"
	"fmt"
	"log"
	"net/http"
	"os"
)

type Resultat struct {
	Resultat string
}

func main() {

	if len(os.Args) == 1 {

		fs := http.FileServer(http.Dir("./static"))

		http.Handle("/static/", http.StripPrefix("/static/", fs))

		http.HandleFunc("/", Aaw.HomePage)

		http.HandleFunc("/ascii-art", Aaw.AsciiPage)

		fmt.Println("Server actually run on : http://localhost:8080")

		log.Fatal(http.ListenAndServe(":8080", nil))
	} else {
		fmt.Println("Usage: go run .")
	}

}
