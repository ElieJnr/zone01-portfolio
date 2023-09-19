package main

import (
	"fmt"
	"unicode"
)

func Apostrophe(str string) string {
	count := 0
	for i := 0; i < len(str); i++ {
		if i > 0 && i+1 < len(str) && str[i] == '\'' && !(unicode.IsLetter(rune(str[i-1])) && unicode.IsLetter(rune(str[i+1]))) {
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

func main() {
	input := "'je cite ' la citation d'un   auteur inconnue qui cite ' une autre citation ' '"
	//word=je n'eleve 'pas' ' de ' 'mouton ' depuis
	result := Apostrophe(input)
	fmt.Println(result)
}
