package main

import (
	"bufio"
	"bytes"
	"fmt"
	"net/http"
	"os"
	"strings"
	"text/template"
)

func render(w http.ResponseWriter, s string, str Resultat) {
	
	tmpl, err := template.ParseFiles("./templates/" + s + ".html")
	if err != nil {
		http.Error(w, "Error 404", http.StatusNotFound)
	}
	tmpl.Execute(w, str)
}

func Display(a []string, t [][]int) string {
	var output bytes.Buffer
	for _, b := range t {
		if b[0] == -1 {
			output.WriteString("\n")
		} else {
			// Itération à travers les indices dans le sous-tableau.
			for i := 1; i < 9; i++ {
				// Itération à travers les indices du sous-tableau.
				for _, j := range b {
					// Écrivez le caractère correspondant à l'indice dans `a` dans le tampon.
					output.WriteString(a[j+i])
				}
				output.WriteString("\n")
			}
		}
	}
	return output.String() // Retourne la sortie sous forme de chaîne de caractères
}

func Finder(str string) (nn [][]int) {
	t := strings.Split(str, "\\n")
	start := 0
	if t[0] == "" && t[1] == "" {
		start = 1
	}
	var n []int
	for i := start; i < len(t); i++ {
		if t[i] != "" {
			for _, v := range t[i] {
				n = append(n, (int(v-32) * 9))
			}
		} else {
			n = append(n, -1)
		}
		nn = append(nn, n)
		n = nil
	}
	return
}

func IsPrintable(s string) bool {
	for _, v := range s {
		if v < 32 || v > 127 {
			return false
		}
	}
	return true
}
func Open_File(s string) (t []string) {
	file, err := os.Open(s + ".txt")
	if err != nil {
		fmt.Println("Error:", err)
	}
	defer file.Close()
	scn := bufio.NewScanner(file)
	for scn.Scan() {
		t = append(t, scn.Text())
	}
	return
}
