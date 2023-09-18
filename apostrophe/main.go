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
		if char == '\'' {
			if i+1 < len(str) && i != 0 && !unicode.IsLetter(rune(str[i-1])) && !unicode.IsLetter(rune(str[i+1])) {
				count++
				fmt.Println(count)
				if count%2 != 0 {
					if !unicode.IsSpace(rune(str[i+1])) {
						str = string(str[:i-2]) + "'" + string(str[i+1:])
					} else {
						str = string(str[:i-1]) + " " + "'" + string(str[i+2:])
					}
					continue
				}
				if count%2 == 0 {
					fmt.Println(count)
					if !unicode.IsSpace(rune(str[i+1])) {
						str = string(str[:i-2]) + "'" + " " + string(str[i+1:])
					} else {
						str = string(str[:i-1]) + "'" + " " + string(str[i+2:])
					}
					continue
				}
			}
		}
	}

	return str
}

func main() {
	input := []string{"je", "n'élève", "pas", "'de", "mouton", "'", "depuis"}
	result := processInput(input)
	fmt.Println(result)
}
