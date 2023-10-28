package models

import (
	"encoding/json"
	"fmt"
	"io"
	"net/http"
)

// Error structure defines the error format with an error code and its corresponding message.
type Error struct {
	Code    int
	Message string
}

// Err is a map linking HTTP status codes to their respective Error structures.
var Err = map[int]Error{
	404: {
		http.StatusNotFound,
		"Not Found",
	},
	500: {
		http.StatusInternalServerError,
		"Internal Server Error",
	},
}

// Band structure defines the format of a music band.
type Band struct {
	ID           int      `json:"id"`
	Image        string   `json:"image"`
	Name         string   `json:"name"`
	Members      []string `json:"members"`
	CreationDate int      `json:"creationDate"`
	FirstAlbum   string   `json:"firstAlbum"`
}

// Event structure defines the format for dates and locations of a band's events.
type Event struct {
	DatesLocations map[string][]string `json:"datesLocations"`
}

// Place structure defines the format of a location.
type Place struct {
	Locations []string `json:"locations"`
	Dates     string   `json:"dates"`
}

// Moment structure defines the format for a list of dates.
type Moment struct {
	Dates []string `json:"dates"`
}

// FetchApi is a helper function to fetch data from the provided API url and unmarshal it into the provided data structure.
func FetchApi(url string, data interface{}) error {
	resp, err := http.Get(url)
	if err != nil {
		return err
	}
	defer resp.Body.Close()

	if resp.StatusCode != 200 {
		return fmt.Errorf("failed with status code %d", resp.StatusCode)
	}

	body, err := io.ReadAll(resp.Body)
	if err != nil {
		return err
	}

	return json.Unmarshal(body, data)
}

///////////////////////////////////////////////////////////////////////////////////////

// FetchArtists fetches a list of artists from the groupie tracker API.
func FetchArtists() ([]Band, error) {
	var artists []Band
	url := "https://groupietrackers.herokuapp.com/api/artists"
	err := FetchApi(url, &artists)
	return artists, err
}

// FetchRelations fetches event relationships for a specific artist using their ID.
func FetchRelations(id int) (Event, error) {
	var relation Event
	url := fmt.Sprintf("https://groupietrackers.herokuapp.com/api/relation/%v", id)
	err := FetchApi(url, &relation)
	return relation, err
}

// FetchLocations fetches the locations related to a specific artist using their ID.
func FetchLocations(id int) (Place, error) {
	var lieux Place
	url := fmt.Sprintf("https://groupietrackers.herokuapp.com/api/locations/%v", id)
	err := FetchApi(url, &lieux)
	return lieux, err
}

// FetchDates fetches the event dates related to a specific artist using their ID.
func FetchDates(id int) (Moment, error) {
	var moments Moment
	url := fmt.Sprintf("https://groupietrackers.herokuapp.com/api/dates/%v", id)
	err := FetchApi(url, &moments)
	return moments, err
}
