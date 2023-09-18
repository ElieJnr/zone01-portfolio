package main

import (
	"fmt"
	"go-reloaded/functions"
)

func main() {
	texte := "hello there try(up),"
	result := functions.Execute(texte)
	fmt.Println(4 % 2)
	fmt.Println(result)
}
