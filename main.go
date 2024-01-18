package main

import (
	"lem-in/utils"
	"os"
)

func main() {
	if len(os.Args) == 2 {
		fichier := os.Args[1]
		utils.Format(fichier)
	}
}
