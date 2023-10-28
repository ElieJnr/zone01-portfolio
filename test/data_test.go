package utils

import (
	"groupie/internals/models"
	"testing"
)

func TestFetchArtists(t *testing.T) {
	artists, err := models.FetchArtists()
	if err != nil {
		t.Errorf("Failed to fetch artists: %s", err)
		return
	}
	if len(artists) == 0 {
		t.Errorf("Expected at least one artist, got none")
	}
}

func TestFetchRelations(t *testing.T) {
	relation, err := models.FetchRelations(1)
	if err != nil {
		t.Errorf("Failed to fetch relation for ID 1: %s", err)
		return
	}
	if len(relation.DatesLocations) == 0 {
		t.Errorf("Expected at least one date-location for relation, got none")
	}
}

func TestFetchLocations(t *testing.T) {
	location, err := models.FetchLocations(1)
	if err != nil {
		t.Errorf("Failed to fetch location for ID 1: %s", err)
		return
	}
	if len(location.Locations) == 0 {
		t.Errorf("Expected at least one location, got none")
	}
}

func TestFetchDates(t *testing.T) {
	moment, err := models.FetchDates(1)
	if err != nil {
		t.Errorf("Failed to fetch dates for ID 1: %s", err)
		return
	}
	if len(moment.Dates) == 0 {
		t.Errorf("Expected at least one date, got none")
	}
}
