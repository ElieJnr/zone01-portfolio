package handlers

import (
	"fmt"
	"groupie/internals/models"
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
	Artist    models.Band
	Associate models.Event
	Lieux     models.Place
	Days      models.Moment
}

// `HomePage` is the handler function for the home page route.
// It fetches and displays a list of artists.
func HomePage(w http.ResponseWriter, r *http.Request) {
	Compare(w, r)
	bands, err := models.FetchArtists()
	if err != nil {
		w.WriteHeader(500)
		utils.Render(w, "error", models.Err[500])
		log.Println("HomePage error:", err)
		return
	}
	utils.Render(w, "home", bands)
}

// `BasePage` is the handler function for the info page route.
// It fetches detailed information about an artist based on a provided ID.
func BasePage(w http.ResponseWriter, r *http.Request) {
	bands, err1 := models.FetchArtists()

	id, err := strconv.Atoi(r.URL.Query().Get("id"))

	if err != nil || (id > len(bands) || id < 1) {
		w.WriteHeader(404)
		utils.Render(w, "error", models.Err[404])
		return
	}
	var Envoi Donnee

	concert, err2 := models.FetchRelations(id)
	Envoi.Associate = concert

	place, err3 := models.FetchLocations(id)
	Envoi.Lieux = place

	moment, err4 := models.FetchDates(id)
	Envoi.Days = moment

	if err1 != nil || err2 != nil || err3 != nil || err4 != nil {
		w.WriteHeader(500)
		utils.Render(w, "error", models.Err[500])
		log.Println("BasePage error:", err)
		return
	}
	for _, band := range bands {
		if band.ID == id {
			Envoi.Artist = band
			break
		}
	}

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
			utils.Render(w, "error", models.Err[404])
			return
		} else {
			if r.Method != method {
				w.WriteHeader(405)
				utils.Render(w, "error", models.Err[405])
				return
			}
		}
		next.ServeHTTP(w, r)
	}
}

func Compare(w http.ResponseWriter, r *http.Request) {
	value := strings.Split(r.FormValue("search"), "_")
	artists, err := models.FetchArtists()
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Println(value[0])
	for _, artist := range artists {
		for i := 0; i < len(artist.Members); i++ {
			if strings.EqualFold(artist.Name, value[0]) {
				http.Redirect(w, r, "/info-page?id="+strconv.Itoa(artist.ID), http.StatusTemporaryRedirect)
				return
			} else if artist.FirstAlbum == value[0] {
				http.Redirect(w, r, "/info-page?id="+strconv.Itoa(artist.ID), http.StatusTemporaryRedirect)
				return
			} else if strconv.Itoa(artist.CreationDate) == strings.ToLower(value[0]) {
				if artist.Name == value[2] {
					http.Redirect(w, r, "/info-page?id="+strconv.Itoa(artist.ID), http.StatusTemporaryRedirect)
				}
				return
			} else if strings.EqualFold(artist.Members[i], value[0]) {
				http.Redirect(w, r, "/info-page?id="+strconv.Itoa(artist.ID), http.StatusTemporaryRedirect)
				return
			}
		}
	}
}
