package handlers

import (
	"groupie/internals/utils"
	"log"
	"net/http"
	"strconv"
	"strings"
)

type routes struct {
	path    string
	handler http.HandlerFunc
	Method  string
}

var Routes = []routes{
	{"/", HomePage, "GET"},
	{"/info-page", BasePage, "GET"},
}

type Donnee struct {
	Artist    utils.Band
	Associate utils.Event
	Lieux     utils.Place
	Days      utils.Moment
}

func HomePage(w http.ResponseWriter, r *http.Request) {
	bands, err := utils.FetchArtists()
	if err != nil {
		http.Error(w, "Failed to fetch bands", http.StatusInternalServerError)
		log.Println("HomePage error:", err)
		return
	}
	utils.Render(w, "home", bands)
}

func BasePage(w http.ResponseWriter, r *http.Request) {
	bands, err := utils.FetchArtists()
	if err != nil {
		http.Error(w, "Failed to fetch bands", http.StatusInternalServerError)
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
		http.Error(w, "Failed to fetch Concerts", http.StatusInternalServerError)
		log.Println("BasePage error:", err)
		return
	}

	Envoi.Associate = concert

	place, err := utils.FetchLocations(r.URL.Query().Get("id"))
	if err != nil && !strings.Contains(r.URL.Path, "?id=") {
		http.Error(w, "Failed to fetch Locations", http.StatusInternalServerError)
		log.Println("BasePage error:", err)
		return
	}
	Envoi.Lieux = place
	moment, err := utils.FetchDates(r.URL.Query().Get("id"))
	if err != nil && !strings.Contains(r.URL.Path, "?id=") {
		http.Error(w, "Failed to fetch Locations", http.StatusInternalServerError)
		log.Println("BasePage error:", err)
		return
	}
	Envoi.Days = moment

	utils.Render(w, "base", Envoi)
}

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
