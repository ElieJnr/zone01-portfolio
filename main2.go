package main

import (
	"fmt"
	"io/ioutil"
	"os"
	"strconv"
	"strings"
)

func Convert(b int) int64 {
	dec, err := strconv.ParseInt(os.Args[1], b, 64)
	if err != nil {
		os.Exit(0)
	}
	//	fmt.Println(dec)
	return dec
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
	var CompareWordsList = []string{"hex", "(bin)", "(low)"}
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
				if content == CompareWordsList[i] { //Compare the final word with the words in the list of possible modifications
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

func compare() string {
	TabWords := IsolatesWords()
	results := IsolateWordInParenthesis()
	var res string
	for i := 0; i < len(results)-1; i++ {
		for j := 0; j < len(TabWords)-1; j++ {
			if results[i] == TabWords[j] {
				res = execute(TabWords[j-1])
				break
			}
		}
	}
	return res
}

func execute(s string) string {
	var total int64
	var res string
	if s == "hex" {
		total = Convert(16)
	}
	res = strconv.Itoa(int(total))
	return res
}

func main() {
	fmt.Println(IsolateWordInParenthesis())
	fmt.Println(compare())
	fmt.Println(IsolatesWords())
	fmt.Println(execute("1E"))
}
