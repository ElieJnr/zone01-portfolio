/* package main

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

func TakeKeywords(s string) string {
	return s[1 : len(s)-1]
}

func ReceiveText() string {
	content, err := ioutil.ReadFile(os.Args[1])
	if err != nil {
		fmt.Println(err)
		os.Exit(0)
	}
	return string(content)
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
	list := strings.Fields(ReceiveText())
	for i, mots := range list {

		if strings.HasPrefix(mots, "(") && strings.HasSuffix(mots, ",") {
			nbr := Atoi(list[i+1])
			for t := i - nbr; t < i; t++ {
				list[t] = execute(TakeKeywords(mots), list[t])
			}
			list[i] = ""
			list[i+1] = ""
		} else if strings.HasPrefix(mots, "(") && strings.HasSuffix(mots, ")") {
			list[i-1] = execute(TakeKeywords(mots), list[i-1])
			list[i] = ""
		}
	}

	return list
}

func pronounCorrector() []string {
	list := FindWord()
	voyelles := []rune{'a', 'A', 'e', 'E', 'i', 'I', 'o', 'O', 'u', 'U', 'y', 'Y'}
	for i, v := range list {
		if v == "a" || v == "A" || v == "an" || v == "An" {
			for j := 0; j < len(voyelles); j++ {
				if strings.HasPrefix(list[i+1], string(voyelles[j])) {
					list[i] = v + "n"
				} else {
					list[i] = "a"
				}
			}
		}
	}
	return list
}

/* func correctPunctuations() []rune {
	list := pronounCorrector()
	listOfPunct := []rune{'.', ',', '!', '?', ':', ';'}
	RuneList := []rune{}
	var phrase string
	for i := 0; i < len(list); i++ {
		phrase += list[i] + " "
	}
	PhraseList := []rune(phrase)
	for j := 0; j < len(PhraseList); j++ {
		for k := 0; k < len(listOfPunct); k++ {
			if PhraseList[j] == listOfPunct[k] {
				if PhraseList[j-1] == ' ' {
					RuneList = append(RuneList, '#')
					RuneList = append(RuneList, listOfPunct[k])
					RuneList = append(RuneList, ' ')
				}
			} else {
				RuneList = append(RuneList, PhraseList[j])
			}
		}
	}
	return RuneList
} */
/*
func displayResult() {
	list := pronounCorrector()
	for i := 0; i < len(list); i++ {
		fmt.Printf("%v ", string(list[i]))
	}
	fmt.Println()
}

func main() {
	displayResult()
}
*/

/* package main

import (
	"fmt"
	"strings"
) */

/* func main() {
	// Exemple de texte à traiter
	texte := "If I make (cap , 3) you breakfast in BED (low) (cap). just say thank you inst (cap) ead of:how (cap) did you get an high level my house (up, 2 ) ? This is so exciting (up, 4)."

	// On cherche la position du mot "cap" entre parenthèses
	pos := strings.Index(texte, "(cap)")

	// Si le mot est trouvé, on vérifie s'il y a un point juste après
	if pos != -1 {
		// On extrait le caractère après le mot "cap"
		car := texte[pos+5 : pos+6]

		// Si c'est un point, on ajoute un espace entre le mot et le point
		if car == "." {
			texte = texte[:pos+5] + " " + texte[pos+5:]
		}
	}

	// On affiche le texte modifié
	fmt.Println(texte)
} */
/*
package main

import (
	"fmt"
	"strings"
)

func main() {
	// Exemple de texte à traiter
	texte := "Je peux (cap). compter jusqu'à (cap, 1000)."

	// On cherche la position du mot "cap" entre parenthèses
	pos := strings.Index(texte, "(cap")

	// Si le mot est trouvé, on vérifie s'il y a un nombre juste après
	if pos != -1 {
		// On extrait la partie du texte après le mot "cap"
		suffixe := texte[pos+4:]

		// On cherche la position de la parenthèse fermante
		end := strings.Index(suffixe, ")")

		// Si la parenthèse est trouvée, on extrait le nombre entre les virgules
		if end != -1 {
			texte = texte[:pos+4] + " " + texte[pos+4:]
		}
	}

	// On affiche le texte modifié
	fmt.Println(texte)
}
*/
package main

import (
	"fmt"
	"regexp"
	"strings"
)

func main() {
	// Exemple de texte à traiter
	texte := "Je suis (cap,3.14)able de faire du code en Go."

	// On crée une expression régulière pour trouver le mot "cap" suivi d'un nombre entre parenthèses
	re := regexp.MustCompile(`\(cap,[0-9.]+\)`)

	// On cherche la première occurrence de l'expression dans le texte
	match := re.FindString(texte)

	// Si on trouve une occurrence, on vérifie s'il y a un point juste après
	if match != "" {
		// On extrait le caractère après l'occurrence
		car := texte[len(match) : len(match)+1]

		// Si c'est un point, on ajoute un espace entre l'occurrence et le point
		if car == "." {
			texte = strings.Replace(texte, match+".", match+" .", 1)
		}
	}

	// On affiche le texte modifié
	fmt.Println(texte)
}
