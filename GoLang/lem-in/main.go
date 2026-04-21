package main

import (
	"ant/config"
	"ant/utils"
	"fmt"
	"os"
)

func main() {

	if len(os.Args) == 2 {
		fichier := os.Args[1]
		ant, start, Room, end, links := utils.Format(fichier)
		config.Connect(ant, start, Room, end, links)
	} else {
		fmt.Println("ERROR: USAGE go run . fichier.txt")
	}
}
