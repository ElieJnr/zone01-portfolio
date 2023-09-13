package main

import (
	"fmt"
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
func execute(s string, m string) string {
	if s == "hex" {
		return strconv.Itoa(int(Convert(m, 16)))
	} else if s == "bin" {
		return strconv.Itoa(int(Convert(m, 2)))
	} else if s == "up" {
		return strings.ToUpper(m)
	} else if s == "low" {
		return strings.ToLower(m)
	} else if s == "cap" {
		return strings.Title(m)
	}
	return "nil"
}
func RecuperateKeyWords(s string) string {
	return s[1 : len(s)-1]
}
func FindWord(s string) []string {
	list := strings.Fields(s)
	for i, mots := range list {
		if strings.HasPrefix(mots, "(") && strings.HasSuffix(mots, ",") {
			nbr, _ := strconv.Atoi(list[i+1])
			KeyWords := RecuperateKeyWords(mots)
			for t := i - nbr; t < i; t++ {
				list[t] = execute(KeyWords, list[t])
			}
			list[i] = ""
			list[i+1] = ""
		}
	}
	return list
}

func displayResult(tab []string) {
	for i := 0; i < len(tab); i++ {
		fmt.Printf("%v", tab[i])
	}
	fmt.Println()
}
func main() {
	displayResult(FindWord())
}
