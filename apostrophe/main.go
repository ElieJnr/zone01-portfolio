package main

import (
	"fmt"
	"strings"
	"unicode"
)

func processInput(words []string) string {
	count := 0
	str := strings.Join(words, " ")
	for i, char := range str {
		if char == '\'' && !(unicode.IsLetter(rune(str[i-1])) && unicode.IsLetter(rune(str[i+1]))) {
			count++
			if count%2 == 1 {
				if !unicode.IsSpace(rune(str[i+1])) {
					str = string(str[:i-1]) + " " + "'" + string(str[i+2:])
				} else {
					str = string(str[:i-1]) + " " + "'" + string(str[i+2:])
				}
			} else {
				if unicode.IsSpace(rune(str[i-1])) {
					str = string(str[:i-1]) + "'" + string(str[i+1:])
				} else {
					str = string(str[:i-1]) + "'" + " " + string(str[i+1:])
				}
			}
		}
		i++
	}
	fmt.Println(count)
	return str
}

func main() {
	input := []string{"je", "n'élève", "pas", "'", "de", "'", "'", "mouton", "'", "depuis"}
	//word=je n'eleve pas ' de' 'mouton ' depuis
	result := processInput(input)
	fmt.Println(result)
}
