package main

import "testing"

func Test_displayResult(t *testing.T) {
	tests := []struct {
		name   string
		result string
	}{
		{"This is so exciting (up, 2)", "This is so exciting (UP, 2)"},
		{"Another test (low, 1)", "Another test (low, 1)"},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			actual := displayResult()
			if actual != tt.result {
				t.Errorf("Expected result: %s, but got: %s", tt.result, actual)
			}
		})
	}
}
