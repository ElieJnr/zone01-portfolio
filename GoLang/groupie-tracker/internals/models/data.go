package models

import (
	"encoding/json"
	"fmt"
	"io"
	"io/ioutil"
	"net/http"
)

// Error structure defines the error format with an error code and its corresponding message.
type Error struct {
	Code    int
	Message string
}

type Searchid struct {
	search []int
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
	400: {
		http.StatusBadRequest,
		"Bad Request",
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

type All struct {
	Band      []Band
	Moment    Moment2
	Place     Place2
	Searchids Searchid
}

// Place structure defines the format of a location.
type Place2 struct {
	Index []struct {
		ID        int      `json:"id"`
		Locations []string `json:"locations"`
		Dates     string   `json:"dates"`
	} `json:"index"`
}

type Place struct {
	Locations []string `json:"locations"`
	Dates     string   `json:"dates"`
}

// Moment structure defines the format for a list of dates.
type Moment2 struct {
	Index []struct {
		ID    int      `json:"id"`
		Dates []string `json:"dates"`
	} `json:"index"`
}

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

func FetchArtists4() Place2 {
	resp, err := http.Get("https://groupietrackers.herokuapp.com/api/locations")
	if err != nil {
		fmt.Println("Error making the HTTP request:", err)
		// return nil
	}
	defer resp.Body.Close()

	if resp.StatusCode != 200 {
		fmt.Println("HTTP request returned a non-200 status code:", resp.Status)
		// return nil
	}

	body, err := ioutil.ReadAll(resp.Body)
	// fmt.Println(string(body))
	if err != nil {
		fmt.Println("Error reading response body:", err)
		// return nil
	}

	var result Place2
	err = json.Unmarshal(body, &result)
	if err != nil {
		fmt.Println("Error unmarshaling JSON:", err)
		// return nil
	}
	// fmt.Println(result)
	return result
}

func FetchArtists3() Moment2 {
	resp, err := http.Get("https://groupietrackers.herokuapp.com/api/dates")
	if err != nil {
		fmt.Println("Error making the HTTP request:", err)
		// return nil
	}
	defer resp.Body.Close()

	if resp.StatusCode != 200 {
		fmt.Println("HTTP request returned a non-200 status code:", resp.Status)
		// return nil
	}

	body, err := ioutil.ReadAll(resp.Body)
	// fmt.Println(string(body))
	if err != nil {
		fmt.Println("Error reading response body:", err)
		// return nil
	}

	var result Moment2
	err = json.Unmarshal(body, &result)
	if err != nil {
		fmt.Println("Error unmarshaling JSON:", err)
		// return nil
	}
	// fmt.Println(result)
	return result
}

func FetchLocations2() ([]Place, error) {
	var lieux []Place
	url := "https://groupietrackers.herokuapp.com/api/locations"
	err := FetchApi(url, &lieux)
	return lieux, err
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
