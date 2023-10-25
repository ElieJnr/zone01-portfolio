package utils

import (
	"html/template"
	"log"
	"net/http"
)

func Render(w http.ResponseWriter, tmplName string, data interface{}) {
	tmpl, err := template.ParseFiles("./templates/" + tmplName + ".html")
	if err != nil {
		http.Error(w, "Failed to parse template", http.StatusInternalServerError)
		log.Println("Error parsing template:", err)
		return
	}

	tmpl.Execute(w, data)
}

func ErrorPage(w http.ResponseWriter, r *http.Request) {
	Render(w, "error", nil)
}
