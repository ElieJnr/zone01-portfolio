package main

import (
	"fmt"
	"io/ioutil"
	"os"
	"strconv"
	"strings"
)

func Convert(b int) {
	dec, err := strconv.ParseInt(os.Args[1], b, 64)
	if err != nil {
		os.Exit(0)
	}
	fmt.Println(dec)
}

func ReceiveText() string {
	content, err := ioutil.ReadFile(os.Args[1])
	if err != nil {
		os.Exit(0)
	}
	return string(content)
}

func IsolateWordInParenthesis() []string {
	s := ReceiveText()
	var CompareWordsList = []string{"hex", "bin"}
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
			for i := 0; i < len(CompareWordsList); i++ {
				if content == CompareWordsList[i] {
					results = append(results, content)
					continue
				}
			}
		}
		if insideParenthesis {
			content += string(ch)
		}
	}
	return results
}

func IsolatesWords() []string {
	sentence := ReceiveText()
	TabWords := strings.Split(sentence, " ")
	return TabWords
}

func main() {
	IsolateWordInParenthesis()
}
