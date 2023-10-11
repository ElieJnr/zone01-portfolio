package Aaw

import (
	"fmt"
	"net/http"
	"strconv"
)

// this function is used to handle the homepage | "/"
func HomePage(w http.ResponseWriter, r *http.Request) {

	result := Resultat{}
	if r.URL.Path != "/" && r.URL.Path != "/ascii-art" {
		ErrorHandler(w, r, 404)
		return
	}
	Render(w, "home", result)

}

// this function is used to handle the ascii-art page | "/ascii-art"
func AsciiPage(w http.ResponseWriter, r *http.Request) {

	result := Resultat{}
	if r.URL.Path != "/ascii-art" && r.URL.Path != "/" {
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
	} else {
		fmt.Println("NOT a POST Method")
		return
	}

	Render(w, "base", result)

	// ErrorHandler(w, r)
}

// this function has the role of handling errors like Error400, Error404 or Error500
func ErrorHandler(w http.ResponseWriter, r *http.Request, nb int) {
	result := Resultat{}
	w.WriteHeader(nb)
	Render(w, "error"+strconv.Itoa(nb), result)
}
