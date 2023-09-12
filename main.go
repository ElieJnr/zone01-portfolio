/* package main

import (
	"fmt"
	"io/ioutil"
	"os"
	"strings"
)

func ReceiveText() string {
	content, err := ioutil.ReadFile(os.Args[1])
	if err != nil {
		os.Exit(0)
	}
	return string(content)
}
func IsolatesWords() []string {
	sentence := ReceiveText()
	TabWords := strings.Split(sentence, " ")
	return TabWords
}
func compare() string {
	TabWords := IsolatesWords()
	var res string

}

func main() {
	fmt.Println(IsolatesWords())
}
*/