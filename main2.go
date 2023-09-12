package main

import (
	"fmt"
	"io/ioutil"
	"os"
	"strconv"
	"strings"
)

func Convert(m string, b int) int64 {
	dec, err := strconv.ParseInt(m, b, 64)
	if err != nil {
		os.Exit(0)
	}
	return dec
}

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
func Compare() []string {
	TabWords := IsolatesWords()
	ListpossibleModif := []string{"(hex)", "(up)"}
	for i := 0; i < len(TabWords); i++ {
		for j := 0; j < len(ListpossibleModif); j++ {
			if TabWords[i] == ListpossibleModif[j] && i != 0 {
				TabWords[i-1] = execute(ListpossibleModif[j], TabWords[i-1])
				TabWords[i] = ""
			} else {
				continue
			}
		}
	}
	return TabWords
}

func execute(s string, m string) string {
	if s == "(hex)" {
		return strconv.Itoa(int(Convert(m, 16)))
	} else if s == "(up)" {
		return strings.ToUpper(m)
	} else if s == "(low)" {
		return strings.ToLower(m)
	} else if s == "(bin)" {
		return strconv.Itoa(int(Convert(m, 2)))
	}
	return "nil"
}
func DisplayJob() {
	FinalTabWords := Compare()
	for i := 0; i < len(FinalTabWords); i++ {
		if FinalTabWords[i] != "" && i != len(FinalTabWords)-1 {
			fmt.Printf("%v ", FinalTabWords[i])
		}
	}
	fmt.Printf("%v \n", FinalTabWords[len(FinalTabWords)-1])
}
func main() {
	DisplayJob()
}
