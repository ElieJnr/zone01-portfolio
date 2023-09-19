package apostrophe

import (
	"unicode"
)

func Apostrophe(str string) string {
	if str == "'" {
		return str
	}
	count := 0
	for i := 0; i < len(str); i++ {
		if str[i] == '\'' && i-1 >= 0 && i+1 < len(str) &&
			!(unicode.IsLetter(rune(str[i-1])) && unicode.IsLetter(rune(str[i+1]))) &&
			!(unicode.IsNumber(rune(str[i-1])) && unicode.IsNumber(rune(str[i+1]))) {
			count++
			if count%2 == 1 {
				if unicode.IsSpace(rune(str[i+1])) {
					str = string(str[:i+1]) + string(str[i+2:])
				}
			}
			if count%2 == 0 {
				if unicode.IsSpace(rune(str[i-1])) {
					str = string(str[:i-1]) + string(str[i:])
				}
			}
		} else if str[i] == '\'' && (i == len(str)-1 || i == 0) {
			count++
			if count%2 == 1 {
				if unicode.IsSpace(rune(str[i+1])) {
					str = string(str[:i+1]) + string(str[i+2:])
				}
			}
			if count%2 == 0 {
				if unicode.IsSpace(rune(str[i-1])) {
					str = string(str[:i-1]) + string(str[i:])
				}
			}
		}
	}
	return str
}
