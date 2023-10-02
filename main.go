package main

import (
	"character/character"
	"os"
	"strings"
)

func main() {
	if len(os.Args) != 2 {
		os.Exit(0)
	}
	recup := strings.Join(character.Display(os.Args[1]), "")
	character.Affichage(recup)
}
