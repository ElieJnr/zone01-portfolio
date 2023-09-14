package main

import (
	"fmt"
	"log"
	"os"
	"strconv"
	"strings"
	"unicode"
)

func Convert(m string, b int) int64 {
	dec, err := strconv.ParseInt(m, b, 64)
	if err != nil {
		os.Exit(0)
	}
	return dec
}
func Capitalize(s string) string {
	ns := strings.ToLower(s)
	str := []byte(ns)
	capitalizeNext := true
	for i := 0; i < len(str); i++ {
		if capitalizeNext && ((str[i] >= 'a' && str[i] <= 'z') || (str[i] >= 'A' && str[i] <= 'Z')) || str[i] >= '0' && str[i] <= '9' {
			if str[i] >= 'a' && str[i] <= 'z' {
				str[i] -= 32
			}
			capitalizeNext = false
		} else if !((str[i] >= 'a' && str[i] <= 'z') || (str[i] >= 'A' && str[i] <= 'Z')) {
			capitalizeNext = true
		} else if str[i] >= 'A' && str[i] <= 'Z' {
			str[i] += 32
		}
	}
	return string(str)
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
		return Capitalize(m)
	}
	return "nil"
}

func TakeKeywords(s string) string {
	return s[1 : len(s)-1]
}

func ReceiveText() string {
	data, err := os.ReadFile(os.Args[1])
	if err != nil {
		log.Fatal(err)
	}
	texte := FixPonctuation(string(data))
	return texte
}

func IsolateKeyword() string {
	texte := ReceiveText()
	var result string

	for i := 0; i < len(texte); i++ {
		if texte[i] == '(' && i != 0 && texte[i-1] != ' ' {
			result += " "
		}
		result += string(texte[i])
		if texte[i] == ')' && i < len(texte)-1 && texte[i+1] != ' ' {
			result += " "
		}
	}

	return result
}
func Atoi(str string) int {
	var nb int
	for _, digit := range str {
		if digit >= '0' && digit <= '9' {
			nb = nb*10 + int(digit-'0')
		}
	}
	return nb
}

func FindWord() []string {
	originalList := strings.Fields(IsolateKeyword())
	resultList := make([]string, 0, len(originalList))

	i := 0
	for i < len(originalList) {
		word := originalList[i]
		if strings.HasPrefix(word, "(") && strings.Contains(word, ",") {
			nbr := Atoi(originalList[i+1])
			keyword := TakeKeywords(word)

			for t := 0; t < nbr && i-1-t >= 0; t++ {
				resultList[len(resultList)-1-t] = execute(keyword, resultList[len(resultList)-1-t])
			}
			i += 2
		} else if strings.HasPrefix(word, "(") && strings.HasSuffix(strings.TrimRight(word, ".,;:!?"), ")") {
			keyword := TakeKeywords(strings.TrimRight(word, ".,;:!?"))
			if len(resultList) > 0 {
				resultList[len(resultList)-1] = execute(keyword, resultList[len(resultList)-1])
			}
			i++
		} else {
			resultList = append(resultList, word)
			i++
		}
	}

	return resultList
}

func pronounCorrector() []string {
	list := FindWord()
	for i, v := range list {
		if v == "a" || v == "A" || v == "an" || v == "An" {
			if len(list[i+1]) > 0 && isVowel(rune(list[i+1][0])) {
				if unicode.IsUpper(rune(v[0])) {
					list[i] = "An"
				} else {
					list[i] = "an"
				}
			} else {
				if unicode.IsUpper(rune(v[0])) {
					list[i] = "A"
				} else {
					list[i] = "a"
				}
			}
		}
	}
	return list
}

func isVowel(ch rune) bool {
	voyelles := "aeiouAEIOU"
	return strings.ContainsRune(voyelles, ch)
}

func FixPonctuation(text string) string {
	fixes := []struct {
		from string
		to   string
	}{
		{":", ": "},
		{",", ", "},
		{";", "; "},
		{".", ". "},
		{"!", "! "},
		{"?", "? "},
		{" :", ": "},
		{" ,", ", "},
		{" ;", "; "},
		{" .", ". "},
		{" !", "! "},
		{" ?", "? "},
		{" )", ")"},
		{"( ", "("},
	}

	for _, f := range fixes {
		text = strings.Replace(text, f.from, f.to, -1)
	}

	return strings.TrimSpace(text)
}
func FinalCorrect(s string) string {
	list := strings.Fields(s)
	return strings.Join(list, " ")
}
func displayResult() {
	list := pronounCorrector()
	result := strings.Join(list, " ")
	result = FixPonctuation(result)
	result = FinalCorrect(result)
	fmt.Println(result)
}

func main() {
	displayResult()
}
