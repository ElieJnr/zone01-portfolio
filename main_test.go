package main

import "testing"

func TestCapitalize(t *testing.T) {
	tests := []struct {
		input  string
		output string
	}{
		{"hello world", "Hello World"},
		{"HELLO WORLD", "Hello World"},
		{"123 hello 456 world", "123 Hello 456 World"},
		{"HELLO 123 world", "Hello 123 World"},
		{"", ""},
	}

	for _, tt := range tests {
		t.Run(tt.input, func(t *testing.T) {
			got := Capitalize(tt.input)
			if got != tt.output {
				t.Errorf("for %s, expected %s but got %s", tt.input, tt.output, got)
			}
		})
	}
}
