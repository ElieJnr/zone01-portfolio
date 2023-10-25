package utils

import (
	"encoding/json"
	"fmt"
	"io"
	"net/http"
)

type Error struct {
	Code    int
	Message string
}

var Err = map[int]Error{
	404: {
		http.StatusNotFound,
		"Not Found",
	},
	405: {
		http.StatusMethodNotAllowed,
		"Method not Allowed",
	},
	500: {
		http.StatusInternalServerError,
		"Internal Server Error",
	},
}

type Band struct {
	ID           int      `json:"id"`
	Image        string   `json:"image"`
	Name         string   `json:"name"`
	Members      []string `json:"members"`
	CreationDate int      `json:"creationDate"`
	FirstAlbum   string   `json:"firstAlbum"`
}

type Event struct {
	DatesLocations map[string][]string `json:"datesLocations"`
}

type Place struct {
	Locations []string `json:"locations"`
	Dates     string   `json:"dates"`
}
type Moment struct {
	Dates []string `json:"dates"`
}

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
func FetchArtists() ([]Band, error) {
	var artists []Band
	url := "https://groupietrackers.herokuapp.com/api/artists"
	err := FetchApi(url, &artists)
	return artists, err
}

func FetchRelations(id string) (Event, error) {
	var relation Event
	url := "https://groupietrackers.herokuapp.com/api/relation/" + id
	err := FetchApi(url, &relation)
	return relation, err
}
func FetchLocations(id string) (Place, error) {
	var lieux Place
	url := "https://groupietrackers.herokuapp.com/api/locations/" + id
	err := FetchApi(url, &lieux)
	return lieux, err
}
func FetchDates(id string) (Moment, error) {
	var moments Moment
	url := "https://groupietrackers.herokuapp.com/api/dates/" + id
	err := FetchApi(url, &moments)
	return moments, err
}
