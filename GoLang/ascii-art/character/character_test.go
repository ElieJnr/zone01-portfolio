package character

import (
	"fmt"
	"strings"
	"testing"
)

func TestDisplay(t *testing.T) {
	s := "je"
	result := strings.Join(Display(s), "")
	expected := "   _         0  (_)        0   _    ___  0  | |  / _ \\ 0  | | |  __/ 0  | |  \\___| 0 _/ |        0|__/         0"
	if result != expected {
		t.Errorf("Test failed: expected %v, but got %v", expected, result)
	}
	fmt.Println("Test passed.")
}
