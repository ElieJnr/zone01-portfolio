package utils

import (
	"html/template"
	"log"
	"net/http"
)

// Render is a utility function that attempts to load and render an HTML template
func Render(w http.ResponseWriter, tmplName string, data interface{}) {
	tmpl, err := template.ParseFiles("./templates/" + tmplName + ".html")
	if err != nil {
		http.Error(w, "Failed to parse template", http.StatusInternalServerError)
		log.Println("Error parsing template:", err)
		return
	}
	tmpl.Execute(w, data)
}
