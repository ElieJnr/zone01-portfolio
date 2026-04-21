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
	{"/searchpage", SearchPage, "GET"},
}

// `Donnee` struct aggregates various data types from the `utils` package.
type Donnee struct {
	Artist    models.Band
	Associate models.Event
	Lieux     models.Place
	Days      models.Moment
}

func SearchPage(w http.ResponseWriter, r *http.Request) {
	var test models.All

	bands, err := models.FetchArtists()
	if err != nil {
		w.WriteHeader(500)
		utils.Render(w, "error", models.Err[500])
		log.Println("HomePage error:", err)
		return
	}

	// Call Compare2 to get the matching IDs
	ids := Compare2(w, r)
	if len(ids) == 0 && r.FormValue("search") != "" {
		http.Redirect(w, r, "/", http.StatusTemporaryRedirect)
	} else if r.FormValue("search") == "" {
		http.Redirect(w, r, "/", http.StatusTemporaryRedirect)
	}
	// Filter the artist data to include only the artists with matching IDs
	var matchingBands []models.Band
	for _, id := range ids {
		for _, band := range bands {
			if band.ID == id {
				matchingBands = append(matchingBands, band)
			}
		}
	}

	// Set the filtered artist data in the test struct
	test.Band = matchingBands

	utils.Render(w, "searchpage", test)
}

// `HomePage` is the handler function for the home page route.
// It fetches and displays a list of artists.
func HomePage(w http.ResponseWriter, r *http.Request) {

	var test models.All
	bands, err := models.FetchArtists()
	test.Band = bands
	bands2 := models.FetchArtists3()
	test.Moment = bands2

	bands3 := models.FetchArtists4()
	test.Place = bands3
	Compare2(w, r)
	if err != nil {
		w.WriteHeader(500)
		utils.Render(w, "error", models.Err[500])
		log.Println("HomePage error:", err)
		return
	}

	utils.Render(w, "home", test)
}

// `BasePage` is the handler function for the info page route.
// It fetches detailed information about an artist based on a provided ID.
func BasePage(w http.ResponseWriter, r *http.Request) {
	bands, err1 := models.FetchArtists()

	id, err := strconv.Atoi(r.URL.Query().Get("id"))

	if err != nil || (id > len(bands) || id < 1) {
		// fmt.Println(err)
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
		fmt.Println(err)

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
		CheckUrl(w, r)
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

func Compare2(w http.ResponseWriter, r *http.Request) []int {
	value := strings.Split(r.FormValue("search"), "# ")
	fmt.Println(value)
	if len(value) > 2 {
		return nil
	}
	if len(value) == 2 {
		if value[1] == "artist/band" || value[1] == "members" || value[1] == "Locations" || value[1] == "firstAlbum" || value[1] == "creationDate" {
			fmt.Println("0")
		} else {
			return nil
		}
	}
	var test models.All
	bands, _ := models.FetchArtists()
	test.Band = bands
	bands2 := models.FetchArtists3()
	test.Moment = bands2
	bands3 := models.FetchArtists4()
	test.Place = bands3
	var res []int
	for j, n := range test.Band {
		for _, member := range n.Members {
			if strings.Contains(strings.ToLower(member), strings.ToLower(value[0])) {
				if Verify(res, n.ID) {
					res = append(res, n.ID)
				}
			}
		}
		for _, location := range test.Place.Index {
			if j < len(location.Locations) && strings.Contains(location.Locations[j], value[0]) {
				if Verify(res, location.ID) {
					res = append(res, location.ID)
				}
			}
		}
		if strings.Contains(strconv.Itoa(n.CreationDate), value[0]) {
			if len(value) == 2 {
				if value[1] == "creationDate" {
					if Verify(res, n.ID) {
						res = append(res, n.ID)
					}
				} else {
					if Verify(res, n.ID) {
						res = append(res, n.ID)
					}
				}
			} else if len(value) == 1 {
				if Verify(res, n.ID) {
					res = append(res, n.ID)
				}
			}
		}
		if strings.Contains(strings.ToLower(n.Name), strings.ToLower(value[0])) {
			if len(value) == 2 {
				if value[1] == "artist/band" {
					if Verify(res, n.ID) {
						res = append(res, n.ID)
					}
				} else if len(value) == 1 {
					if Verify(res, n.ID) {
						res = append(res, n.ID)
					}
				}
			}
		}
		if strings.EqualFold(n.FirstAlbum, value[0]) {
			if Verify(res, n.ID) {
				res = append(res, n.ID)
			}
		}
	}
	fmt.Println(res)
	return res
}

func Verify(first_result []int, id int) bool {
	for _, s := range first_result {
		if id == s {
			return false
		}
	}
	return true
}
func CheckUrl(w http.ResponseWriter, r *http.Request) {
	url := r.URL.String()
	tab := strings.Split(url, "?")
	for _, route := range Routes {
		if len(tab) > 1 {
			if tab[0] == route.path {
				newtab := strings.Split(tab[1], "=")
				if newtab[0] == "id" || newtab[0] == "search" {
					continue
				} else {
					w.WriteHeader(400)
					utils.Render(w, "error", models.Err[400])
					return
				}
			}
		}
	}
}
