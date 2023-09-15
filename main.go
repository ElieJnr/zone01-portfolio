package main

import (
	"functions/functions"
	"log"
)

func main() {
	result := functions.DisplayResult()
	err := functions.WriteResultToFile("result.txt", result+"\n")
	if err != nil {
		log.Fatalf("Erreur lors de l'écriture dans le fichier: %v", err)
	}
}
