package character

import (
	"reflect"
	"testing"
)

func TestCompare(t *testing.T) {
	tests := []struct {
		name    string
		args    string
		want    []int
		wantErr string
	}{
		{
			name:    "authorized_string",
			args:    "test",
			want:    []int{756, 621, 747, 756},
			wantErr: "",
		},
		{
			name:    "unauthorized_string",
			args:    "§",
			want:    nil,
			wantErr: "No authorized character",
		},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			got, err := Compare(tt.args)
			if err != tt.wantErr {
				t.Fatalf("Compare() error = %v, wantErr %v", err, tt.wantErr)
			}
			if !reflect.DeepEqual(got, tt.want) {
				t.Errorf("Compare() = %v, want %v", got, tt.want)
			}
		})
	}
}

func TestDisplay(t *testing.T) {
	tests := []struct {
		name string
		want []string
	}{
		// TODO: Add test cases.
	}
	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			if got := Display(); !reflect.DeepEqual(got, tt.want) {
				t.Errorf("Display() = %v, want %v", got, tt.want)
			}
		})
	}
}
