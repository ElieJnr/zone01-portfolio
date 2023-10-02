package main

import (
	"fmt"
	"os"
	"strings"
)

func main() {
	if len(os.Args) == 2 && os.Args[1] != "" {
		partie := strings.Split(os.Args[1], "\\"+"n")
		fund := "standard.txt"
		Traitement(partie, fund)
	}
	if len(os.Args) == 3 && os.Args[1] != "" {
		banner := os.Args[2]
		if banner == "standard" || banner == "thinkertoy" || banner == "shadow" {
			var fund string
			switch banner {
			case "standard":
				fund = "standard.txt"
			case "thinkertoy":
				fund = "thinkertoy.txt"
			case "shadow":
				fund = "shadow.txt"
			}
			partie := strings.Split(os.Args[1], "\\"+"n")
			Traitement(partie, fund)
		} else {
			fmt.Println("Usage: go run . [STRING] [BANNER]")
			fmt.Println("EX: go run . texte standard")
			os.Exit(0)
		}
	}
}
