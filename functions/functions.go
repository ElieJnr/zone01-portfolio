package functions

import (
	"log"
	"os"
	"regexp"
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
	var r string
	if s == "hex" {
		r = strconv.Itoa(int(Convert(m, 16)))
	} else if s == "bin" {
		r = strconv.Itoa(int(Convert(m, 2)))
	} else if s == "up" {
		r = strings.ToUpper(m)
	} else if s == "low" {
		r = strings.ToLower(m)
	} else if s == "cap" {
		r = Capitalize(m)
	} else {
		r = m
	}
	return r
}

func TakeKeywords(s string) string {
	return s[1 : len(s)-1]
}

func ReceiveText(s string) (string, error) {
	data, err := os.ReadFile(s)
	if err != nil {
		log.Fatal(err)
	}
	texte := FixPonctuation(string(data))
	return texte, err
}

func IsolateKeyword(s string) string {
	texte, _ := ReceiveText(s)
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
func OriginalList() []string {
	originalList := strings.Fields(IsolateKeyword(os.Args[1]))
	return originalList
}

func FindWord(originalList []string) []string {
	resultList := make([]string, 0, len(originalList))
	i := 0
	for i < len(originalList) {
		word := originalList[i]
		if strings.HasPrefix(word, "(") && i+1 < len(originalList) && strings.Contains(word, ",") {
			var nbr int
			if Checker(originalList[i+1]) {
				nbr = Atoi(originalList[i+1])
			} else {
				resultList = append(resultList, word)
				resultList = append(resultList, originalList[i+1])
			}
			keyword := TakeKeywords(word)
			switch keyword {
			case "up", "low", "cap":
				if nbr <= i {
					for t := 0; t < nbr && i-1-t >= 0; t++ {
						resultList[len(resultList)-1-t] = execute(keyword, resultList[len(resultList)-1-t])
					}
				} else if nbr > i {
					for t := 0; t < i && i-1-t >= 0; t++ {
						resultList[len(resultList)-1-t] = execute(keyword, resultList[len(resultList)-1-t])
					}
				}
				i += 2
			default:
				resultList = append(resultList, word)
				i++
			}
		} else if strings.HasPrefix(word, "(") && strings.HasSuffix(word, ")") && i != 0 {
			keyword := TakeKeywords(word)
			resultList[len(resultList)-1] = execute(keyword, resultList[len(resultList)-1])
			i++
		} else if strings.HasPrefix(word, "(") && strings.HasSuffix(word, ")") && i == 0 {
			switch word {
			case "(up)", "(low)", "(cap)", "(hex)", "(bin)":
				resultList = append(resultList, "")
			default:
				resultList = append(resultList, word)
			}
			i++
		} else {
			resultList = append(resultList, word)
			i++
		}
	}
	return resultList
}

func Checker(s string) bool {
	re := regexp.MustCompile(`^[0-9]+\)$`)
	return re.MatchString(s)
}

func PronounCorrector() []string {
	list := FindWord(OriginalList())
	for i, v := range list {
		if (v == "a" || v == "A" || v == "an" || v == "An") && i != len(list)-1 {
			if (len(list[i+1]) > 0 && i != len(list)) && (IsVowel(rune(list[i+1][0])) || SilentH(list[i+1])) {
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

func IsVowel(ch rune) bool {
	voyelles := "aeiouAEIOU"
	return strings.ContainsRune(voyelles, ch)
}
func SilentH(s string) bool {
	list := []string{"her", "heir", "hon", "hour"}
	for i := 0; i < len(list); i++ {
		if strings.HasPrefix(strings.ToLower(s), list[i]) {
			return true
		}
	}
	return false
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
	punctuations := []string{".", ",", ":", ";", "!", "?"}
	for _, punct := range punctuations {
		for _, v := range punctuations {
			for strings.Contains(text, punct+" "+v) {
				text = strings.Replace(text, punct+" "+v, punct+v, -1)
			}
		}
	}
	return strings.TrimSpace(text)
}

func FinalCorrect(s string) string {
	punctuations := []string{".", ",", ":", ";", "!", "?"}
	for _, punct := range punctuations {
		for _, v := range punctuations {
			for strings.Contains(s, punct+" "+v) {
				s = strings.Replace(s, punct+" "+v, punct+v, -1)
			}
		}
	}
	return strings.TrimSpace(s)
}

func DisplayResult() string {
	list := PronounCorrector()
	result := strings.Join(list, " ")
	result = FixPonctuation(result)
	tab := strings.Fields(result)
	result = strings.Join(tab, " ")
	result = FixPonctuation(result)
	list0 := strings.Fields(result)
	result = strings.Join(FindWord(list0), " ")
	result = FinalCorrect(result)

	return result
}

func Affichage(s string) string {
	return DisplayResult()
}

func WriteResultToFile(filename string, content string) error {
	file, err := os.OpenFile(filename, os.O_WRONLY|os.O_CREATE|os.O_TRUNC, 0644)
	if err != nil {
		return err
	}
	defer file.Close()
	_, err = file.WriteString(content)
	return err
}
