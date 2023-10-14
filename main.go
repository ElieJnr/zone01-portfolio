package main

import (
	Aaw "Aaw/functions"
	"fmt"
)

type Resultat struct {
	Resultat string
}

func main() {

	/* 	fs := http.FileServer(http.Dir("./static"))

	   	http.Handle("/static/", http.StripPrefix("/static/", fs))

	   	http.HandleFunc("/", Aaw.HomePage)

	   	http.HandleFunc("/ascii-art", Aaw.AsciiPage)

	   	fmt.Println("Server actually run on : http://localhost:8080")

	   	log.Fatal(http.ListenAndServe(":8080", nil)) */

	fmt.Println(Aaw.Display(Aaw.Open_File("standard"), Aaw.Finder("Je suis")))
}
