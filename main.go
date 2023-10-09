package main

import (
	"log"
	"net/http"
)

type Resultat struct {
	Resultat string
	Content  string
}

func main() {

	h1 := func(w http.ResponseWriter, r *http.Request) {
		result := Resultat{}

		render(w, "home", result)

	}
	h2 := func(w http.ResponseWriter, r *http.Request) {
		result := Resultat{}

		if r.Method == "POST" {

			banner := r.FormValue("bouton")
			texte := r.FormValue("texte")

			if !IsPrintable(texte) {
				http.Error(w, "Erreur 400", http.StatusBadRequest)
				return
			}

			if len(texte) > 0 {

				t := Finder(texte)
				n := Open_File(banner)

				result.Resultat = Display(n, t)
			}

		}

		render(w, "base", result)

	}

	http.HandleFunc("/", h1)
	http.HandleFunc("/ascii-art", h2)
	// http.HandleFunc("/about", h2)

	log.Fatal(http.ListenAndServe(":8080", nil))
}
