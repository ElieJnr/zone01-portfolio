package main

import (
	"fmt"
	"log"
	"net/http"
	"strconv"
)

type Resultat struct {
	Resultat string
	Content  string
}

func main() {

	http.HandleFunc("/", func(w http.ResponseWriter, r *http.Request) {

		result := Resultat{}
		if r.URL.Path != "/" {
			ErrorHandler(w, r, 404)
			return
		}
		render(w, "home", result)

		// ErrorHandler(w, r)

	})

	http.HandleFunc("/ascii-art", func(w http.ResponseWriter, r *http.Request) {

		result := Resultat{}
		if r.URL.Path != "/ascii-art" {
			ErrorHandler(w, r, 404)
			return
		}
		if r.Method == "POST" {

			banner := r.FormValue("bouton")
			texte := r.FormValue("texte")

			if !IsPrintable(texte) {
				ErrorHandler(w, r, 400)
				return
			}

			if len(texte) > 0 {
				if banner != "" {
					t := Finder(texte)
					n := Open_File(banner)
					if len(n) != 855 {
						ErrorHandler(w, r, 500)
						return
					}
					result.Resultat = Display(n, t)
				}
			}
		}

		render(w, "base", result)

		// ErrorHandler(w, r)
	})
	fmt.Println("Server actually run on : http://localhost:8080")
	log.Fatal(http.ListenAndServe(":8080", nil))

}

func ErrorHandler(w http.ResponseWriter, r *http.Request, nb int) {
	result := Resultat{}
	render(w, "error"+strconv.Itoa(nb), result)
}
