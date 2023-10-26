package handlers

import (
	"groupie/internals/utils"
	"log"
	"net/http"
	"strconv"
	"strings"
)

// `routes` struct represents an individual route with its path, handler function, and associated HTTP method.
type routes struct {
	path    string
	handler http.HandlerFunc
	Method  string
}
// `Routes` is a slice containing the available routes for the application.
var Routes = []routes{
	{"/", HomePage, "GET"},
	{"/info-page", BasePage, "GET"},
}
// `Donnee` struct aggregates various data types from the `utils` package.
type Donnee struct {
	Artist    utils.Band
	Associate utils.Event
	Lieux     utils.Place
	Days      utils.Moment
}
// `HomePage` is the handler function for the home page route.
// It fetches and displays a list of artists.
func HomePage(w http.ResponseWriter, r *http.Request) {
	bands, err := utils.FetchArtists()
	if err != nil {
		w.WriteHeader(500)
		utils.Render(w, "error", utils.Err[500])
		log.Println("HomePage error:", err)
		return
	}
	utils.Render(w, "home", bands)
}

// `BasePage` is the handler function for the info page route.
// It fetches detailed information about an artist based on a provided ID.
func BasePage(w http.ResponseWriter, r *http.Request) {
	bands, err := utils.FetchArtists()
	if err != nil {
		w.WriteHeader(500)
		log.Println("BasePage error:", err)
		utils.Render(w, "error", utils.Err[500])
		return
	}
	id, err := strconv.Atoi(r.URL.Query().Get("id"))
	if (id > len(bands) || id <= 0) && strings.Contains(r.URL.Path, "?id=") {
		w.WriteHeader(404)
		utils.Render(w, "error", utils.Err[404])
		return
	}
	if err != nil && strings.Contains(r.URL.Path, "?id=") {
		w.WriteHeader(404)
		utils.Render(w, "error", utils.Err[404])
		return
	}
	var Envoi Donnee

	for _, band := range bands {
		if band.ID == id {
			Envoi.Artist = band
			break
		}
	}

	concert, err := utils.FetchRelations(r.URL.Query().Get("id"))
	if err != nil && !strings.Contains(r.URL.Path, "?id=") {
		utils.Render(w, "error", utils.Err[404])
		log.Println("BasePage error:", err)
		return
	}

	Envoi.Associate = concert

	place, err := utils.FetchLocations(r.URL.Query().Get("id"))
	if err != nil && !strings.Contains(r.URL.Path, "?id=") {
		utils.Render(w, "error", utils.Err[404])
		log.Println("BasePage error:", err)
		return
	}
	Envoi.Lieux = place
	moment, err := utils.FetchDates(r.URL.Query().Get("id"))
	if err != nil && !strings.Contains(r.URL.Path, "?id=") {
		utils.Render(w, "error", utils.Err[404])
		log.Println("BasePage error:", err)
		return
	}
	Envoi.Days = moment

	utils.Render(w, "base", Envoi)
}
// `Middleware` ensures that a request matches one of the predefined routes and has the correct HTTP method.
func Middleware(next http.HandlerFunc) http.HandlerFunc {
	return func(w http.ResponseWriter, r *http.Request) {
		found := false
		var method string
		for _, route := range Routes {
			if r.URL.Path == route.path {
				found = true
				method = route.Method
				break
			}
		}

		if !found {
			w.WriteHeader(404)
			utils.Render(w, "error", utils.Err[404])
			return
		} else {
			if r.Method != method {
				w.WriteHeader(405)
				utils.Render(w, "error", utils.Err[405])
				return
			}
		}
		next.ServeHTTP(w, r)
	}
}
