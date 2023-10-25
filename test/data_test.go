package utils

import (
	"groupie/internals/utils"
	"testing"
)

func TestFetchArtists(t *testing.T) {
	artists, err := utils.FetchArtists()
	if err != nil {
		t.Errorf("Failed to fetch artists: %s", err)
		return
	}
	if len(artists) == 0 {
		t.Errorf("Expected at least one artist, got none")
	}
}

func TestFetchRelations(t *testing.T) {
	relation, err := utils.FetchRelations("1")
	if err != nil {
		t.Errorf("Failed to fetch relation for ID 1: %s", err)
		return
	}
	if len(relation.DatesLocations) == 0 {
		t.Errorf("Expected at least one date-location for relation, got none")
	}
}

func TestFetchLocations(t *testing.T) {
	location, err := utils.FetchLocations("1")
	if err != nil {
		t.Errorf("Failed to fetch location for ID 1: %s", err)
		return
	}
	if len(location.Locations) == 0 {
		t.Errorf("Expected at least one location, got none")
	}
}

func TestFetchDates(t *testing.T) {
	moment, err := utils.FetchDates("1")
	if err != nil {
		t.Errorf("Failed to fetch dates for ID 1: %s", err)
		return
	}
	if len(moment.Dates) == 0 {
		t.Errorf("Expected at least one date, got none")
	}
}
