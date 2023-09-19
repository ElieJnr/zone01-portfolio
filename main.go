package main

import (
	readnwrite "go-reloaded/ReadnWrite"
	"go-reloaded/apostrophe"
	"go-reloaded/functions"
	"os"
)

func main() {
	texte := readnwrite.ReadFile(os.Args[1])
	result := functions.Execute(texte)
	result = apostrophe.Apostrophe(result)
	readnwrite.WriteToFile(apostrophe.Apostrophe(result))
}
