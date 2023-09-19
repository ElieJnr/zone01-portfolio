package functions

import (
	"regexp"
	"strconv"
	"strings"
	"unicode"
)

func FixPonctuation(s string) string {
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
		s = strings.Replace(s, f.from, f.to, -1)
	}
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
func IsolateKeyword(s string) string {
	var result string
	for i := 0; i < len(s); i++ {
		if s[i] == '(' && i != 0 && s[i-1] != ' ' {
			result += " "
		}
		result += string(s[i])
		if s[i] == ')' && i < len(s)-1 && s[i+1] != ' ' {
			result += " "
		}
	}

	return result
}
func OriginalList(input string) []string {
	originalList := strings.Fields(IsolateKeyword(input))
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
			switch keyword {
			case "hex", "bin":
				resultat := execute(keyword, resultList[len(resultList)-1])
				if resultat == "0" {
					resultList[len(resultList)-1] = ""
				} else {
					resultList[len(resultList)-1] = execute(keyword, resultList[len(resultList)-1])
				}
			case "low", "up", "cap":
				resultList[len(resultList)-1] = execute(keyword, resultList[len(resultList)-1])
			default:
				resultList = append(resultList, word)
			}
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
func Convert(m string, b int) int64 {
	dec, _ := strconv.ParseInt(m, b, 64)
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
func Checker(s string) bool {
	re := regexp.MustCompile(`^[0-9]+\)$`)
	return re.MatchString(s)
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
func TakeKeywords(s string) string {
	return s[1 : len(s)-1]
}
func PronounCorrector(list []string) []string {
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
func Apostrophe(s string) string {
	WordList := strings.Fields(s)
	var result []string
	i := 0
	for i < len(WordList) {
		if WordList[i] == "'" {
			// Attach to the preceding word if available
			if i > 0 && len(result) > 0 {
				result[len(result)-1] += WordList[i]
			}

			// Attach to the following word if available
			if i < len(WordList)-1 && WordList[i+1] != "'" {
				result = append(result, WordList[i]+WordList[i+1])
				i += 2
				continue
			}
		} else {
			result = append(result, WordList[i])
		}
		i++
	}

	return strings.Join(result, " ")
}

func Correct(s string) string {
	list := strings.Fields(s)
	for i, v := range list {
		if strings.HasPrefix(v, "''") || strings.HasSuffix(v, "''") {
			list[i] = strings.Replace(v, "''", "'", -1)
		}
		if strings.HasPrefix(v, "'") && !strings.HasSuffix(v, "'") && i+1 != len(list) {
			if !strings.HasSuffix(list[i+1], "'") {
				list[i] = strings.TrimPrefix(v, "'")
			}
		}
		if strings.HasSuffix(v, "'") && !strings.HasPrefix(v, "'") && i != 0 {
			if !strings.HasPrefix(list[i-1], "'") {
				list[i] = strings.TrimSuffix(v, "'")
			}
		}
		if strings.HasSuffix(v, "'") && !strings.HasPrefix(v, "'") && i == 0 {
			list[i] = strings.TrimSuffix(v, "'")
		}
	}
	return strings.Join(list, " ")
}
func CorrectApostrophe(s string) string {
	s = Apostrophe(s)
	s = Correct(s)
	return s
}
func Execute(s string) string {
	s = FixPonctuation(s)
	s = IsolateKeyword(s)
	originallist := OriginalList(s)
	originallist = PronounCorrector(originallist)
	s = strings.Join(originallist, " ")
	s = FixPonctuation(s)
	tab := strings.Fields(s)
	s = strings.Join(tab, " ")
	s = FixPonctuation(s)
	s = IsolateKeyword(s)
	tab = strings.Fields(s)
	s = strings.Join(FindWord(tab), " ")
	s = FixPonctuation(s)
	tab = strings.Fields(s)
	s = strings.Join(FindWord(tab), " ")
	result := FinalCorrect(s)
	result = CorrectApostrophe(result)
	result = FixPonctuation(result)
	return result
}
