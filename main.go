package main

import (
	"fmt"
	"io/ioutil"
	"os"
	"strings"
)

/* func Convert(b int) {
	dec, err := strconv.ParseInt(os.Args[1], b, 64)
	if err != nil {
		os.Exit(0)
	}
	fmt.Println(dec)
} */

func ReceiveText() string {
	content, err := ioutil.ReadFile(os.Args[1])
	if err != nil {
		os.Exit(0)
	}
	return string(content)
}

func IsolateWordInParenthesis() {
	s := ReceiveText()
	var insideParenthesis bool
	var content string
	var results []string

	for _, ch := range s {
		if ch == '(' {
			insideParenthesis = true
			content = "" // Reset content
			continue
		}
		if ch == ')' {
			insideParenthesis = false
			results = append(results, content)
			continue
		}
		if insideParenthesis {
			content += string(ch)
		}
	}

	for _, result := range results {
		fmt.Println(strings.TrimSpace(result))
	}
}

func main() {
	IsolateWordInParenthesis()
}
