package Aaw

import (
	"net/http"
	"testing"
)

func TestRender(t *testing.T) {
	type args struct {
		w   http.ResponseWriter
		s   string
		str Resultat
	}
	tests := []struct {
		name string
		args args
	}{
		// TODO: Add test cases.
	}
	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			Render(tt.args.w, tt.args.s, tt.args.str)
		})
	}
}
