package main

import "log"

func main() {
	result := DisplayResult()
	err := WriteResultToFile("result.txt", result+"\n")
	if err != nil {
		log.Fatalf("Erreur lors de l'écriture dans le fichier: %v", err)
	}
}
