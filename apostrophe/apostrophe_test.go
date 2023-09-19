package main

import (
	"fmt"
	"testing"
)

func TestApostrophe(t *testing.T) {
	tests := []struct {
		input    string
		expected string
	}{
		{
			input:    "a ' Sidy '",
			expected: "a 'Sidy'",
		},
		{
			input:    "'Sidy'",
			expected: "'Sidy'",
		},
		{
			input:    "' Sidy'",
			expected: "'Sidy'",
		},
		{
			input:    "'Sidy '",
			expected: "'Sidy'",
		},
		{
			input:    "It's ' amazing '",
			expected: "It's 'amazing'",
		},
		{
			input:    "It's 'amazing '",
			expected: "It's 'amazing'",
		},
		{
			input:    "It's' amazing '",
			expected: "It's 'amazing'",
		},
		{
			input:    "Harold Wilson: just ' I am an optimist, but an optimist who carries a raincoat. ' an",
			expected: "Harold Wilson: just 'I am an optimist, but an optimist who carries a raincoat.' an",
		},
	}

	for _, test := range tests {
		if output := CorrectApostrophe(test.input); output != test.expected {
			t.Errorf("❌Fail")
		} else {
			fmt.Println("✅Pass")
		}
	}
}
