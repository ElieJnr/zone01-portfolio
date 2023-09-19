package readnwrite

import (
	"fmt"
	"go-reloaded/apostrophe"
	"log"
	"os"
)

func ReadFile(s string) string {
	data, err := os.ReadFile(s)
	if err != nil {
		log.Fatal(err)
	}
	return string(data)
}

func WriteToFile(s string) {

	file, err := os.Create(os.Args[2])
	if err != nil {
		fmt.Printf("Erreur lors de la création du fichier : %s\n", err)
		return
	}
	defer file.Close()

	_, err = file.WriteString(apostrophe.Apostrophe(s + "\n"))
	if err != nil {
		fmt.Printf("Erreur lors de l'écriture dans le fichier : %s\n", err)
		return
	}
}
