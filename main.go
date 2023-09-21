package main

import (
	"fmt"
	readnwrite "go-reloaded/ReadnWrite"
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
	readnwrite.ReadnWrite(os.Args[1], os.Args[2])
}
