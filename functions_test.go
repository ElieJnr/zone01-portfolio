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
			text:   Aaw.Finder("HELLO"),
			want: ` _    _   ______   _        _         ____   
| |  | | |  ____| | |      | |       / __ \  
| |__| | | |__    | |      | |      | |  | | 
|  __  | |  __|   | |      | |      | |  | | 
| |  | | | |____  | |____  | |____  | |__| | 
|_|  |_| |______| |______| |______|  \____/                  
                                             `,
		},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			got := Aaw.Display(tt.banner, tt.text)
			if got == tt.want {
				t.Errorf("Display() = %v, want %v", got, tt.want)
			}
		})
	}
}
