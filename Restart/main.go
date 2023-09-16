package main

import (
	"fmt"
	"go-reloaded/functions"
)

func main() {
	texte := "je suis (  Ok man(           up                 , 2   )                             )"
	result := functions.Execute(texte)
	fmt.Println(result)
}
