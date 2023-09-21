package main

import (
	"fmt"
	readnwrite "go-reloaded/ReadnWrite"
	"go-reloaded/functions"
	"os"
	"runtime"
	"strings"
)

func main() {
	defer func() {
		if r := recover(); r != nil {
			if err, ok := r.(runtime.Error); ok && strings.Contains(err.Error(), "out of range") {
				fmt.Println("Teste autre chose frerot")
			} else {
				panic(r)
			}
		}
	}()
	if len(os.Args) != 3 {
		os.Exit(0)
	}
	texte := readnwrite.ReadFile(os.Args[1])
	result := functions.Execute(texte)
	result = functions.Execute(result)
	readnwrite.WriteToFile((result))
}
