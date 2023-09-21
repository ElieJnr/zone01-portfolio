package functions

import (
	"fmt"
	formattage "go-reloaded/TextFormat"
	"go-reloaded/apostrophe"
	"regexp"
	"strconv"
	"strings"
)

func ProcessWord(originalList []string) []string {
	resultList := make([]string, 0, len(originalList))
	i := 0
	for i < len(originalList) {
		word := originalList[i]
		if strings.HasPrefix(word, "(") &&
			i+1 < len(originalList) && strings.Contains(word, ",") {
			var nbr int
			if Checker(originalList[i+1]) {
				nbr = extractNumber(originalList[i+1])
			} else {
				resultList = append(resultList, word)
				resultList = append(resultList, originalList[i+1])
			}
			keyword := TakeKeywords(word)
			switch keyword {
			case "up", "low", "cap":
				if nbr <= i {
					for t := 0; t < nbr && i-1-t >= 0; t++ {
						if len(resultList)-1-t > 0 {
							resultList[len(resultList)-1-t] =
								ApplyTransform(keyword, resultList[len(resultList)-1-t])
						}
					}
				} else if nbr > i {
					for t := 0; t < i && i-1-t >= 0; t++ {
						if len(resultList)-1-t > 0 {
							resultList[len(resultList)-1-t] =
								ApplyTransform(keyword, resultList[len(resultList)-1-t])
						}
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
				resultat := ApplyTransform(keyword, resultList[len(resultList)-1])
				if resultat == "0" {
					resultList[len(resultList)-1] = "0"
				} else {
					resultList[len(resultList)-1] =
						ApplyTransform(keyword, resultList[len(resultList)-1])
				}
			case "low", "up", "cap":
				resultList[len(resultList)-1] =
					ApplyTransform(keyword, resultList[len(resultList)-1])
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
func ApplyTransform(s string, m string) string {
	var r string
	if s == "hex" {
		r = (Convert(m, 16))
	} else if s == "bin" {
		r = Convert(m, 2)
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
func Convert(m string, b int) string {
	dec, err := strconv.ParseInt(m, b, 64)
	if err != nil {
		return m
	}
	return strconv.Itoa(int(dec))
}
func Capitalize(s string) string {
	ns := strings.ToLower(s)
	str := []byte(ns)
	capitalizeNext := true
	for i := 0; i < len(str); i++ {
		if capitalizeNext && ((str[i] >= 'a' && str[i] <= 'z') ||
			(str[i] >= 'A' && str[i] <= 'Z')) || str[i] >= '0' && str[i] <= '9' {
			if str[i] >= 'a' && str[i] <= 'z' {
				str[i] -= 32
			}
			capitalizeNext = false
			} else if !((str[i] >= 'a' && str[i] <= 'z') || (str[i] >= 'A' && str[i] <= 'Z')) {
			fmt.Println(string(str[i]))
			capitalizeNext = true
		} else if str[i] >= 'A' && str[i] <= 'Z' {
			str[i] += 32
		}
	}
	return string(str)
}
func Checker(s string) bool { //Sert a trier la partie apres la virgule qui pourrait contenir autre chose qu'un nombre et une parenthese
	re := regexp.MustCompile(`^[0-9]+\)$`)
	return re.MatchString(s)
}
func extractNumber(str string) int {
	num, _ := strconv.Atoi(strings.TrimRight(strings.TrimSpace(str), ")"))
	return num
}
func TakeKeywords(s string) string {
	return s[1 : len(s)-1]
}

func Execute(s string) string { //Dans cette foncton est appele la majeur partie des fonctions elle a pour but de formatter le texte au format voulu par les instructions du projet
	tab := formattage.ExecuteFormat(s)
	s = strings.Join(ProcessWord(tab), " ")
	s = formattage.FixPonctuation(s)
	tab = strings.Fields(s)
	s = strings.Join(ProcessWord(tab), " ")
	result := formattage.FinalCorrect(s)
	result = formattage.FixPonctuation(result)
	result = strings.Join(formattage.ExecuteFormat(result), " ")
	result = formattage.FinalCorrect(result)
	result = apostrophe.ExecuteApostrophe(result)
	result = strings.Join(strings.Fields(result), " ")
	return result
}
