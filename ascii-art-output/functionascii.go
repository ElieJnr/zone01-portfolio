package main

import (
	"bufio"
	"fmt"
	"os"
	"strings"
)

func Ascii(s string) []int {
	asciiMap := make(map[rune]int)
	for i := ' '; i <= '~'; i++ {
		asciiMap[i] = int(i)
	}
	input := []rune(s)
	var ligne []int
	for _, char := range input {
		asciiValue, exists := asciiMap[char]
		if exists {
			ligne = append(ligne, ((asciiValue - 32) * 9))
		} else {
			fmt.Println("Caractere invalide")
			os.Exit(0)
		}
	}
	return ligne
}

func Traitement(partie []string, f string, outpfile string) {
	debut := 0
	if partie[0] == "" && partie[1] == "" {
		debut = 1
	}
	for j := debut; j < len(partie); j++ {
		if partie[j] != "" {
			position := Ascii(partie[j])
			data := Optionelfs(f)
			const numOfTabs = 8
			tabs := make([][]string, numOfTabs)
			for i := 1; i <= numOfTabs; i++ {
				for _, p := range position {
					tabs[i-1] = append(tabs[i-1], data[p+i])
				}
			}
			output,_:= os.Create(outpfile)
			for _, tab := range tabs {
				tab := strings.Join(tab, "")
				fmt.Fprintln(output, tab)
			}
		} else {
			fmt.Println("")
		}
	}
}

func Optionelfs(f string) []string {
	file, _ := os.Open(f)
	var lines []string
	fichier := bufio.NewScanner(file)
	fichier.Split(bufio.ScanLines)
	for fichier.Scan() {
		lines = append(lines, fichier.Text())
	}
	return lines
}
