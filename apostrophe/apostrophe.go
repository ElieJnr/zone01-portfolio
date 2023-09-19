package main

import (
	"fmt"
	"strings"
	"unicode"
)

func Apostrophe(str string) []string {
	var result string
	count := 0
	for i := 0; i < len(str); i++ {
		if str[i] == 39 && i+1 <= len(str) && i != 0 &&
			!(unicode.IsLetter(rune(str[i-1])) && unicode.IsLetter(rune(str[i+1]))) &&
			!(unicode.IsNumber(rune(str[i-1])) && unicode.IsNumber(rune(str[i+1]))) {
			count++
			result += " " + string(str[i]) + " "
		} else if str[i] == 39 && i == 0 {
			result += " " + string(str[i]) + " "
		} else if str[i] == 39 && i+1 != len(str)-1 {
			result += " " + string(str[i]) + " "
		} else {
			result += string(str[i])
		}
	}
	fmt.Println(result)
	return strings.Fields(result)
}
func CorrectApostrophe(tab []string) string {
	result := strings.Join(tab, " ")
	count := 0
	for i := 0; i < len(result); i++ {
		if result[i] == 39 {
			count++
			if count%2 == 1 {
				result = string(result[:i+1]) + string(result[i+2:])
			}
			if count%2 == 0 {
				result = string(result[:i-1]) + string(result[i:])
			}
		}
	}
	return result
}
func main() {
	text := " 'a ''b' "
	tab := (Apostrophe(text))
	fmt.Println(CorrectApostrophe(tab))
}
