package apostrophe

import (
	"strings"
	"unicode"
)

func Apostrophe(str string) []string {
	var result string
	for i := 0; i < len(str); i++ {
		if str[i] == 39 && i != len(str)-1 && i != 0 {
			if unicode.IsLetter(rune(str[i-1])) && unicode.IsLetter(rune(str[i+1])) {
				result += "'"
			} else {
				result += " ' "
			}
		} else if str[i] != 39 {
			result += string(str[i])
		} else if str[i] == 39 && i == 0 {
			result += " ' "
		} else if str[i] == 39 && i == len(str)-1 {
			result += " ' "
		}
	}
	return strings.Fields(result)
}

func CorrectApostrophe(tab []string) string {
	var count int
	for i := 0; i < len(tab); i++ {
		if tab[i] == "'" {
			count++
			if count%2 == 1 && i != len(tab)-1 {
				tab[i+1] = "'" + tab[i+1]
				tab[i] = ""
			} else if count%2 == 0 && i > 0 {
				tab[i-1] = tab[i-1] + "'"
				tab[i] = ""
			}
		}
	}
	return strings.Join(tab, " ")
}

func ExecuteApostrophe(text string) string {
	tab := Apostrophe(text)
	result := CorrectApostrophe(tab)
	return result
}
