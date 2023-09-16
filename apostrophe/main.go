package main

import (
	"fmt"
	"strings"
)

func Apostrophe(s string) string {
	WordList := strings.Fields(s)
	var result string
	insideQuotes := false

	for _, v := range WordList {
		if strings.HasPrefix(v, "'") {
			insideQuotes = !insideQuotes
		}

		if insideQuotes || strings.HasPrefix(v, "'") || strings.HasSuffix(v, "'") {
			result += v + " "
		}
	}
	result = strings.TrimSpace(result)

	fmt.Println(result)
	return result
}

func main() {
	sentence := "I'am a 'test' ' test '"
	//expected : "'test' ' test '"
	Apostrophe(sentence)
}
