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

	http.HandleFunc("/", func(w http.ResponseWriter, r *http.Request) {

		result := Resultat{}
        
		render(w, "home", result)

		// ErrorHandler(w, r)

	})

	http.HandleFunc("/ascii-art", func(w http.ResponseWriter, r *http.Request) {

		result := Resultat{}

		if r.Method == "POST" {

			banner := r.FormValue("bouton")
			texte := r.FormValue("texte")

			if !IsPrintable(texte) {
				http.Error(w, "Erreur 400", http.StatusBadRequest)
				return
			}

			if len(texte) > 0 {
				if banner != "" {
					t := Finder(texte)
					n := Open_File(banner)
					if len(n) != 855 {
						http.Error(w, "error 500", 500)
						return
					}
					result.Resultat = Display(n, t)
				}
			}
		}

		render(w, "base", result)

		// ErrorHandler(w, r)
	})

	log.Fatal(http.ListenAndServe(":8080", nil))

}

// func ErrorHandler(w http.ResponseWriter, r *http.Request) {
// 	if r.URL.Path == "/" || r.URL.Path == "/ascii-art" {
// 		http.Error(w, "ERROR 404", 404)
// 		return
// 	}
// }
