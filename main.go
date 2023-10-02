package main

import (
	"character/character"
	"strings"
)

func main() {
	recup := strings.Join(character.Display(), "")
	character.Affichage(recup)
}
