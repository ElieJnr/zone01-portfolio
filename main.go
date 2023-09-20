package main

import (
	readnwrite "go-reloaded/ReadnWrite"
	"go-reloaded/functions"
	"os"
)

func main() {
	texte := readnwrite.ReadFile(os.Args[1])
	result := functions.Execute(texte)
	readnwrite.WriteToFile((result))
}
