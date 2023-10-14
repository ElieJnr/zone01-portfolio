package main

import (
	Aaw "Aaw/functions"
	"testing"
)

func TestDisplay(t *testing.T) {
	tests := []struct {
		name   string
		banner []string
		text   [][]int
		want   string
	}{
		{
			name:   "Test1",
			banner: Aaw.Open_File("standard"),
			text:   Aaw.Finder("Je suis"),
			want: `      _                              _        
			| |                            (_)       
			| |   ___         ___   _   _   _   ___  
		_   | |  / _ \       / __| | | | | | | / __| 
	   | |__| | |  __/       \__ \ | |_| | | | \__ \ 
		\____/   \___|       |___/  \__,_| |_| |___/ 
													 
																											
`,
		},
		{
			name:   "test2",
			banner: Aaw.Open_File("standard"),
			text:   Aaw.Finder(""),
			want:   "",
		},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			got := Aaw.Display(tt.banner, tt.text)
			if got != tt.want {
				t.Errorf("Display() = %v, want %v", got, tt.want)
			}
		})
	}
}
