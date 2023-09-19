package main

import (
	"fmt"
	"go-reloaded/functions"
)

func main() {
	texte := "(A(hex)(bin))"
	result := functions.Execute(texte)
	fmt.Println(result)
}
