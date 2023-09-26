package main

import (
	"character/character"
	"fmt"
	"os"
	"strings"
)

func main() {
	Prototype := strings.Split(os.Args[1], "\\"+"n")
	fmt.Println(Prototype)
	for k := 0; k < len(Prototype); k++ {
		if Prototype[k] != "" {
			pos := character.Compare(Prototype[k])
			data := character.Data()
			const numOfTabs = 8
			tabs := make([][]string, numOfTabs)

			for offset := 1; offset <= numOfTabs; offset++ {
				for _, p := range pos {
					tabs[offset-1] = append(tabs[offset-1], data[p+offset])
				}
			}

			for _, tab := range tabs {
				fmt.Println(strings.Join(tab, ""))
			}
		} else {
			fmt.Println("")
		}
	}
}
