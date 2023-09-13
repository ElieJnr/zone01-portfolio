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
	ListpossibleModif := []string{"(hex)", "(low)", "(up)", "(low)", "(cap)"}
	ListPossibleModifLetter := []string{"up", "low", "cap"}
	ListeNbr := make([]int, 10001)
	for i := 0; i <= 10000; i++ {
		ListeNbr[i] = i
	}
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
	for k := 0; k < len(TabWords); k++ {
		for l := 0; l < len(ListPossibleModifLetter); l++ {
			for n := 0; n < len(ListeNbr); n++ {
				if TabWords[k] == "("+ListPossibleModifLetter[l]+","+strconv.Itoa(ListeNbr[n])+")" {
					for t := k - n; t < k; t++ {
						TabWords[t] = execute(ListPossibleModifLetter[l], TabWords[t])
					}
					TabWords[k] = ""
				} else {
					continue
				}
			}
		}
	}
	return TabWords
}

func execute(s string, m string) string {
	if s == "(hex)" {
		return strconv.Itoa(int(Convert(m, 16)))
	} else if s == "(bin)" {
		return strconv.Itoa(int(Convert(m, 2)))
	} else if s == "up" || s == "(up)" {
		return strings.ToUpper(m)
	} else if s == "low" || s == "(low)" {
		return strings.ToLower(m)
	} else if s == "cap" || s == "(cap)" {
		return strings.Title(m)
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
	fmt.Printf("%v", FinalTabWords[len(FinalTabWords)-1])
	fmt.Println()
}
func main() {
	DisplayJob()
}
