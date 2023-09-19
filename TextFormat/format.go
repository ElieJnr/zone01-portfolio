package formattage

import (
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
	punctuations := []string{".", ",", ":", ";", "!", "?", ")"}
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
func PronounCorrector(list []string) []string {
	for i, v := range list {
		if (v == "a" || v == "A" || v == "an" || v == "An") && i != len(list)-1 {
			if (len(list[i+1]) > 0 && i != len(list)) &&
				(IsVowel(rune(list[i+1][0])) || SilentH(list[i+1])) {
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
	punctuations := []string{".", ",", ":", ";", "!", "?", ")", "'"}
	for _, punct := range punctuations {
		for _, v := range punctuations {
			for strings.Contains(s, punct+" "+v) {
				s = strings.Replace(s, punct+" "+v, punct+v, -1)
			}
		}
	}
	return strings.TrimSpace(s)
}
func ExecuteFormat(s string) []string {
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
	return tab
}
