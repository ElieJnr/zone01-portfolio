package Aaw

import (
	"net/http"
	"strconv"
	"text/template"
)

type Resultat struct {
	Resultat string
	LastWord string
}

func Render(w http.ResponseWriter, s string, str Resultat) {

	tmpl, err := template.ParseFiles("./templates/" + s + ".html")
	if err != nil {
		http.Error(w, "Error 404", http.StatusNotFound)
	}
	tmpl.Execute(w, str)
}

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
				result.LastWord = texte
			}
		}
	} else {
		ErrorHandler(w, r, 405)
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
