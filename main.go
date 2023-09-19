package main

import (
	readnwrite "go-reloaded/ReadnWrite"
	formattage "go-reloaded/TextFormat"
	"go-reloaded/apostrophe"
	"go-reloaded/functions"
	"os"
	"strings"
)

func main() {
	texte := readnwrite.ReadFile(os.Args[1])
	result := functions.Execute(texte)
	result = apostrophe.Apostrophe(result)
	readnwrite.WriteToFile(strings.Join(formattage.ExecuteFormat(result), " "))
}
